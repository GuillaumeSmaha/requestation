use crate::config::AuthLdapConfig;
use ldap3::{LdapConnAsync, LdapConnSettings, Scope, SearchEntry};
use std::time::Duration;

#[derive(Debug)]
pub enum LdapError {
    ConnectionFailed(String),
    BindFailed(String),
    SearchFailed(String),
    UserNotFound,
    InvalidCredentials,
    GroupCheckFailed(String),
}

impl std::fmt::Display for LdapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LdapError::ConnectionFailed(e) => write!(f, "LDAP connection failed: {}", e),
            LdapError::BindFailed(e) => write!(f, "LDAP bind failed: {}", e),
            LdapError::SearchFailed(e) => write!(f, "LDAP search failed: {}", e),
            LdapError::UserNotFound => write!(f, "User not found in LDAP"),
            LdapError::InvalidCredentials => write!(f, "Invalid LDAP credentials"),
            LdapError::GroupCheckFailed(e) => write!(f, "Group membership check failed: {}", e),
        }
    }
}

impl std::error::Error for LdapError {}

#[derive(Debug, Clone)]
pub struct LdapUserInfo {
    pub email: Option<String>,
}

/// Authenticate a user against an LDAP server
pub async fn authenticate_ldap(
    config: &AuthLdapConfig,
    username: &str,
    password: &str,
) -> Result<LdapUserInfo, LdapError> {
    // Build LDAP URL
    let protocol = if config.tls_enabled { "ldaps" } else { "ldap" };
    let ldap_url = format!("{}://{}:{}", protocol, config.host, config.port);

    tracing::info!(
        "Attempting LDAP authentication for user: {} at {}",
        username,
        ldap_url
    );

    // Configure connection settings
    let mut settings = LdapConnSettings::new();
    settings = settings.set_conn_timeout(Duration::from_secs(10));

    if config.tls_skip_verify {
        settings = settings.set_no_tls_verify(true);
    }

    // Connect to LDAP server
    let (conn, mut ldap) = LdapConnAsync::with_settings(settings.clone(), &ldap_url)
        .await
        .map_err(|e| LdapError::ConnectionFailed(e.to_string()))?;

    // Spawn connection driver
    ldap3::drive!(conn);

    // First, bind with service account to search for user
    ldap.simple_bind(&config.bind_dn, &config.bind_password)
        .await
        .map_err(|e| LdapError::BindFailed(format!("Service account bind failed: {}", e)))?
        .success()
        .map_err(|e| LdapError::BindFailed(format!("Service account bind failed: {}", e)))?;

    // Search for user DN and attributes
    let filter = config.user_filter.replace("{username}", username);

    // Build list of attributes to fetch
    let mut attrs = vec!["dn", "cn"];
    if let Some(email_attr) = &config.email_attribute {
        attrs.push(email_attr.as_str());
    }

    let (rs, _res) = ldap
        .search(&config.user_base_dn, Scope::Subtree, &filter, attrs)
        .await
        .map_err(|e| LdapError::SearchFailed(e.to_string()))?
        .success()
        .map_err(|e| LdapError::SearchFailed(e.to_string()))?;

    if rs.is_empty() {
        tracing::warn!("User {} not found in LDAP", username);
        return Err(LdapError::UserNotFound);
    }

    let entry = SearchEntry::construct(rs[0].clone());
    let user_dn = entry.dn.clone();

    // Extract email if configured
    let email = if let Some(email_attr) = &config.email_attribute {
        entry
            .attrs
            .get(email_attr)
            .and_then(|values| values.first())
            .cloned()
    } else {
        None
    };

    tracing::info!("Found user DN: {}", user_dn);
    if let Some(ref email_val) = email {
        tracing::info!("Found user email: {}", email_val);
    }

    // Unbind service account
    let _ = ldap.unbind().await;

    // Reconnect and bind with user credentials
    let (conn, mut ldap) = LdapConnAsync::with_settings(settings.clone(), &ldap_url)
        .await
        .map_err(|e| LdapError::ConnectionFailed(e.to_string()))?;

    ldap3::drive!(conn);

    // Try to bind with user credentials
    let bind_result = ldap.simple_bind(&user_dn, password).await;

    match bind_result {
        Ok(result) => {
            if result.success().is_err() {
                tracing::warn!("Invalid credentials for user: {}", username);
                return Err(LdapError::InvalidCredentials);
            }
        }
        Err(e) => {
            tracing::warn!("Bind failed for user {}: {}", username, e);
            return Err(LdapError::InvalidCredentials);
        }
    }

    tracing::info!("User {} authenticated successfully", username);

    // Check group membership if required
    if !config.group_required.is_empty() {
        check_group_membership(&mut ldap, config, &user_dn).await?;
    }

    let _ = ldap.unbind().await;

    Ok(LdapUserInfo { email })
}

/// Check if user is member of required groups
async fn check_group_membership(
    ldap: &mut ldap3::Ldap,
    config: &AuthLdapConfig,
    user_dn: &str,
) -> Result<(), LdapError> {
    let group_base_dn = config
        .group_base_dn
        .as_ref()
        .ok_or_else(|| LdapError::GroupCheckFailed("group_base_dn not configured".to_string()))?;

    let group_filter = config
        .group_filter
        .as_ref()
        .unwrap_or(&"(member={dn})".to_string())
        .replace("{dn}", user_dn);

    let (rs, _res) = ldap
        .search(group_base_dn, Scope::Subtree, &group_filter, vec!["cn"])
        .await
        .map_err(|e| LdapError::GroupCheckFailed(e.to_string()))?
        .success()
        .map_err(|e| LdapError::GroupCheckFailed(e.to_string()))?;

    let user_groups: Vec<String> = rs
        .iter()
        .map(|entry| SearchEntry::construct(entry.clone()).dn)
        .collect();

    tracing::debug!("User groups: {:?}", user_groups);

    // Check if user is member of ALL required groups
    let mut missing_groups = Vec::new();

    for required_group in &config.group_required {
        let is_member = user_groups
            .iter()
            .any(|user_group| user_group.contains(required_group));

        if !is_member {
            missing_groups.push(required_group.clone());
        }
    }

    if !missing_groups.is_empty() {
        tracing::warn!(
            "User not member of required groups: {:?}. Missing: {:?}",
            config.group_required,
            missing_groups
        );
        return Err(LdapError::GroupCheckFailed(format!(
            "User not member of required groups: {:?}",
            missing_groups
        )));
    }

    tracing::info!(
        "User is member of all {} required groups",
        config.group_required.len()
    );
    Ok(())
}
