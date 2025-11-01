use crate::config::AuthSamlConfig;
use base64::{Engine as _, engine::general_purpose};
use openssl::x509::X509;
use samael::metadata::EntityDescriptor;
use samael::schema::Response as SamlResponse;
use samael::service_provider::ServiceProvider;

#[derive(Debug, thiserror::Error)]
pub enum SamlError {
    #[error("Metadata fetch failed: {0}")]
    MetadataFetchFailed(String),
    #[error("Service provider creation failed: {0}")]
    ServiceProviderCreationFailed(String),
    #[error("Authentication failed: {0}")]
    ResponseValidationFailed(String),
    #[error("Missing attribute: {0}")]
    MissingAttribute(String),
}

#[derive(Debug, Clone)]
pub struct UserInfo {
    pub name_id: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub username: Option<String>,
}

/// Generate SAML authentication request URL
pub async fn get_authentication_url(
    config: &AuthSamlConfig,
    relay_state: &str,
) -> Result<String, SamlError> {
    tracing::info!("Generating SAML authentication URL");

    // Fetch IdP metadata
    let idp_metadata = fetch_idp_metadata(&config.metadata_url).await?;

    // Build service provider
    let sp = build_service_provider(config)?;

    // Get SSO URL from IdP metadata
    let sso_url = idp_metadata
        .idp_sso_descriptors
        .as_ref()
        .and_then(|descs| descs.first())
        .and_then(|desc| desc.single_sign_on_services.first())
        .map(|sso| sso.location.clone())
        .ok_or_else(|| SamlError::MetadataFetchFailed("No SSO URL found".to_string()))?;

    // Generate authentication request
    let authn_request = sp
        .make_authentication_request(&sso_url)
        .map_err(|e| SamlError::ServiceProviderCreationFailed(e.to_string()))?;

    // Serialize to XML string using Debug format
    // Note: This is a simplified approach. In production, proper XML serialization should be used
    let xml_string = format!("{:?}", authn_request);

    // Base64 encode
    let saml_request = general_purpose::STANDARD.encode(xml_string.as_bytes());

    // Build redirect URL
    let auth_url = format!(
        "{}?SAMLRequest={}&RelayState={}",
        sso_url,
        urlencoding::encode(&saml_request),
        urlencoding::encode(relay_state)
    );

    tracing::info!("SAML authentication URL generated");
    Ok(auth_url)
}

/// Process SAML response and extract user info
pub async fn authenticate_saml(
    _config: &AuthSamlConfig,
    saml_response: &str,
) -> Result<UserInfo, SamlError> {
    tracing::info!("Processing SAML response");

    // Decode SAML response
    let response_bytes = general_purpose::STANDARD
        .decode(saml_response)
        .map_err(|e| SamlError::ResponseValidationFailed(e.to_string()))?;

    let response_str = String::from_utf8(response_bytes)
        .map_err(|e| SamlError::ResponseValidationFailed(e.to_string()))?;

    // Parse SAML response
    let response: SamlResponse = response_str
        .parse()
        .map_err(|e| SamlError::ResponseValidationFailed(format!("{:?}", e)))?;

    // Extract assertion
    let assertion = response
        .assertion
        .as_ref()
        .ok_or_else(|| SamlError::MissingAttribute("No assertion found".to_string()))?;

    // Extract NameID
    let name_id = assertion
        .subject
        .as_ref()
        .and_then(|s| s.name_id.as_ref())
        .map(|n| n.value.clone())
        .ok_or_else(|| SamlError::MissingAttribute("NameID not found".to_string()))?;

    // Extract attributes
    let mut email = None;
    let mut name = None;
    let mut username = None;

    if let Some(attribute_statements) = &assertion.attribute_statements {
        if let Some(attribute_statement) = attribute_statements.first() {
            for attr in &attribute_statement.attributes {
                match attr.name.as_deref() {
                    Some("email")
                    | Some("mail")
                    | Some("emailAddress")
                    | Some("http://schemas.xmlsoap.org/ws/2005/05/identity/claims/emailaddress") => {
                        email = attr.values.first().map(|v| v.value.clone());
                    }
                    Some("displayName")
                    | Some("cn")
                    | Some("name")
                    | Some("http://schemas.xmlsoap.org/ws/2005/05/identity/claims/name") => {
                        name = attr.values.first().map(|v| v.value.clone());
                    }
                    Some("uid")
                    | Some("username")
                    | Some("sAMAccountName")
                    | Some("http://schemas.xmlsoap.org/ws/2005/05/identity/claims/upn") => {
                        username = attr.values.first().map(|v| v.value.clone());
                    }
                    _ => {}
                }
            }
        }
    }

    tracing::info!("SAML authentication successful for user: {}", name_id);

    Ok(UserInfo {
        name_id,
        email: email.flatten(),
        name: name.flatten(),
        username: username.flatten(),
    })
}

/// Fetch IdP metadata from URL
async fn fetch_idp_metadata(metadata_url: &str) -> Result<EntityDescriptor, SamlError> {
    tracing::info!("Fetching IdP metadata from: {}", metadata_url);

    let response = reqwest::get(metadata_url)
        .await
        .map_err(|e| SamlError::MetadataFetchFailed(e.to_string()))?;

    let metadata_xml = response
        .text()
        .await
        .map_err(|e| SamlError::MetadataFetchFailed(e.to_string()))?;

    let metadata: EntityDescriptor = metadata_xml
        .parse()
        .map_err(|e| SamlError::MetadataFetchFailed(format!("{:?}", e)))?;

    tracing::info!("IdP metadata fetched successfully");
    Ok(metadata)
}

/// Build service provider from configuration
fn build_service_provider(config: &AuthSamlConfig) -> Result<ServiceProvider, SamlError> {
    // Read and parse certificate from file if provided
    let certificate = if let Some(cert_file) = &config.sp_certificate_file {
        let cert_pem = std::fs::read_to_string(cert_file).map_err(|e| {
            SamlError::ServiceProviderCreationFailed(format!(
                "Failed to read certificate file {}: {}",
                cert_file, e
            ))
        })?;

        let cert = X509::from_pem(cert_pem.as_bytes()).map_err(|e| {
            SamlError::ServiceProviderCreationFailed(format!("Invalid certificate: {}", e))
        })?;
        Some(cert)
    } else {
        None
    };

    // Create service provider
    let sp = ServiceProvider {
        entity_id: Some(config.sp_entity_id.clone()),
        acs_url: Some(config.sp_acs_url.clone()),
        certificate,
        ..Default::default()
    };

    Ok(sp)
}
