use axum::{
    Json,
    extract::State,
    http::{
        StatusCode,
        header::{HeaderMap, SET_COOKIE},
    },
    response::{IntoResponse, Redirect, Response},
};
use common::{ApiResponse, AuthConfigResponse, LoginRequest, RegisterRequest, User};
use uuid::Uuid;

use crate::{
    AppState,
    auth::{create_jwt, hash_password, verify_password},
    handlers::utils::{
        create_jwt_redirect, create_jwt_response, create_logout_cookie, update_last_login,
    },
    models::UserDb,
};

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Response, StatusCode> {
    // Check if registration is enabled
    if !state.config.auth.enable_registration {
        return Ok(Json(ApiResponse::<String>::error(
            "Registration is disabled.".to_string(),
        ))
        .into_response());
    }

    // Check if username/password authentication is enabled
    if !state.config.auth.enable_username_password_login {
        return Ok(Json(ApiResponse::<String>::error(
            "Registration is disabled. Please use an external authentication provider.".to_string(),
        ))
        .into_response());
    }

    // Check if username already exists
    let existing_user = sqlx::query_as::<_, UserDb>("SELECT * FROM users WHERE username = $1")
        .bind(&payload.username)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if existing_user.is_some() {
        return Ok(Json(ApiResponse::<String>::error(
            "Username already exists".to_string(),
        ))
        .into_response());
    }

    // Hash password
    let password_hash =
        hash_password(&payload.password).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Create user
    let user_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, username, email, password_hash, auth_provider) VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(user_id)
    .bind(&payload.username)
    .bind(&payload.email)
    .bind(&password_hash)
    .bind("local")
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Create JWT and response
    let token = create_jwt(
        user_id,
        &state.config.auth.jwt_secret,
        state.config.auth.jwt_expiration_hours,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(create_jwt_response(
        token,
        &state.config.auth.cookie_name,
        state.config.auth.cookie_max_age_days,
        &state.config.auth.cookie_same_site,
        state.config.auth.cookie_secure,
        "Registration successful".to_string(),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Response, StatusCode> {
    // Try database authentication first (if enabled)
    let mut user_id: Option<Uuid> = None;
    let mut auth_source = "unknown";

    if state.config.auth.enable_username_password_login {
        // Find user in database
        if let Ok(Some(user)) =
            sqlx::query_as::<_, UserDb>("SELECT * FROM users WHERE username = $1")
                .bind(&payload.username)
                .fetch_optional(&state.db)
                .await
        {
            // Verify password
            if let Some(password_hash) = &user.password_hash {
                if let Ok(true) = verify_password(&payload.password, password_hash) {
                    user_id = Some(user.id);
                    auth_source = "database";
                    tracing::info!("User {} authenticated via database", payload.username);
                }
            }
        }
    }

    // If database auth failed or disabled, try LDAP providers
    if user_id.is_none() {
        for provider in &state.config.auth.providers {
            if provider.provider_type == "ldap" {
                if let Some(ldap_config) = provider.as_ldap() {
                    tracing::info!("Trying LDAP provider: {}", provider.name);

                    match crate::auth::providers::ldap::authenticate_ldap(
                        &ldap_config,
                        &payload.username,
                        &payload.password,
                    )
                    .await
                    {
                        Ok(ldap_user_info) => {
                            tracing::info!(
                                "User {} authenticated via LDAP provider: {}",
                                payload.username,
                                provider.name
                            );

                            // Find or create user in database
                            user_id = Some(
                                find_or_create_external_user(
                                    &state,
                                    &payload.username,
                                    &ldap_user_info.email,
                                    &None,
                                    "LDAP",
                                    &provider.name,
                                    &payload.username, // Use username as external_subject for LDAP
                                )
                                .await?,
                            );
                            auth_source = &provider.name;
                            break;
                        }
                        Err(e) => {
                            tracing::warn!(
                                "LDAP authentication failed for provider {}: {}",
                                provider.name,
                                e
                            );
                            continue;
                        }
                    }
                }
            }
        }
    }

    // Check if authentication succeeded
    let user_id = match user_id {
        Some(id) => id,
        None => {
            tracing::warn!("Authentication failed for user: {}", payload.username);
            return Ok(Json(ApiResponse::<String>::error(
                "Invalid credentials".to_string(),
            ))
            .into_response());
        }
    };

    tracing::info!(
        "User {} successfully authenticated via {}",
        payload.username,
        auth_source
    );

    // Update last login timestamp
    update_last_login(&state.db, user_id).await;

    // Create JWT and response
    let token = create_jwt(
        user_id,
        &state.config.auth.jwt_secret,
        state.config.auth.jwt_expiration_hours,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(create_jwt_response(
        token,
        &state.config.auth.cookie_name,
        state.config.auth.cookie_max_age_days,
        &state.config.auth.cookie_same_site,
        state.config.auth.cookie_secure,
        "Login successful".to_string(),
    ))
}

pub async fn get_me(
    State(state): State<AppState>,
    user_id: Uuid,
) -> Result<Json<ApiResponse<User>>, StatusCode> {
    let user = sqlx::query_as::<_, UserDb>("SELECT * FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(ApiResponse::success(user.into())))
}

pub async fn delete_account(
    State(state): State<AppState>,
    user_id: Uuid,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    // Delete user (cascade will delete subdomains and requests)
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(ApiResponse::success(())))
}

pub async fn logout(State(state): State<AppState>) -> Result<Response, StatusCode> {
    let cookie = create_logout_cookie(&state.config.auth.cookie_name);
    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, cookie.parse().unwrap());

    Ok((
        headers,
        Json(ApiResponse::success("Logout successful".to_string())),
    )
        .into_response())
}

pub async fn refresh(
    State(state): State<AppState>,
    crate::middleware::AuthUser(user_id): crate::middleware::AuthUser,
) -> Result<Response, StatusCode> {
    let token = create_jwt(
        user_id,
        &state.config.auth.jwt_secret,
        state.config.auth.jwt_expiration_hours,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(create_jwt_response(
        token,
        &state.config.auth.cookie_name,
        state.config.auth.cookie_max_age_days,
        &state.config.auth.cookie_same_site,
        state.config.auth.cookie_secure,
        "Token refreshed".to_string(),
    ))
}

pub async fn get_auth_providers(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<common::AuthProvidersResponse>>, StatusCode> {
    let providers: Vec<common::AuthProvider> = state
        .config
        .auth
        .providers
        .iter()
        .map(|p| common::AuthProvider {
            name: p.name.clone(),
            provider_type: p.provider_type.clone(),
            icon_url: p.icon_url.clone(),
        })
        .collect();

    let response = common::AuthProvidersResponse {
        enable_username_password_login: state.config.auth.enable_username_password_login,
        enable_registration: state.config.auth.enable_registration,
        providers,
    };

    Ok(Json(ApiResponse::success(response)))
}

/// Find or create a user authenticated via external provider (LDAP, OIDC, SAML)
async fn find_or_create_external_user(
    state: &AppState,
    username: &str,
    email: &Option<String>,
    name: &Option<String>,
    provider_type: &str,
    provider_name: &str,
    external_subject: &str,
) -> Result<Uuid, StatusCode> {
    // Try to find existing user by external_subject and provider first
    if let Ok(Some(user)) = sqlx::query_as::<_, UserDb>(
        "SELECT * FROM users WHERE auth_provider = $1 AND external_subject = $2",
    )
    .bind(provider_name)
    .bind(external_subject)
    .fetch_optional(&state.db)
    .await
    {
        tracing::info!(
            "Found existing user {} for {} provider",
            username,
            provider_type
        );
        return Ok(user.id);
    }

    // Try to find existing user by username (for migration of existing users)
    if let Ok(Some(user)) = sqlx::query_as::<_, UserDb>("SELECT * FROM users WHERE username = $1")
        .bind(username)
        .fetch_optional(&state.db)
        .await
    {
        // Update existing user with external_subject and auth_provider
        sqlx::query("UPDATE users SET auth_provider = $1, external_subject = $2 WHERE id = $3")
            .bind(provider_name)
            .bind(external_subject)
            .bind(user.id)
            .execute(&state.db)
            .await
            .map_err(|e| {
                tracing::error!("Failed to update user with external auth info: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

        tracing::info!(
            "Updated existing user {} with {} provider info",
            username,
            provider_type
        );
        return Ok(user.id);
    }

    // Create new user for external authentication
    let user_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, username, email, name, password_hash, auth_provider, external_subject) 
         VALUES ($1, $2, $3, $4, NULL, $5, $6)"
    )
        .bind(user_id)
        .bind(username)
        .bind(email)
        .bind(name)
        .bind(provider_name)
        .bind(external_subject)
        .execute(&state.db)
        .await
        .map_err(|e| {
            tracing::error!("Failed to create {} user: {}", provider_type, e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    tracing::info!(
        "Created new user {} from {} provider: {}",
        username,
        provider_type,
        provider_name
    );
    if name.is_some() {
        tracing::info!("  with name: {:?}", name);
    }
    if email.is_some() {
        tracing::info!("  with email: {:?}", email);
    }
    Ok(user_id)
}

pub async fn get_config(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<AuthConfigResponse>>, StatusCode> {
    let config = AuthConfigResponse {
        hostname: state.config.server.hostname.clone(),
        capture_mode: state.config.server.capture_mode.clone(),
        jwt_refresh_interval_minutes: state.config.auth.jwt_refresh_interval_minutes,
        enable_subdomain_configuration: state.config.auth.enable_subdomain_configuration,
    };

    Ok(Json(ApiResponse::success(config)))
}

/// Get CSRF token endpoint - generates and sets CSRF cookie
pub async fn get_csrf_token(State(state): State<AppState>) -> Result<Response, StatusCode> {
    use crate::middleware::{create_csrf_cookie, generate_csrf_token};

    let token = generate_csrf_token();
    let cookie = create_csrf_cookie(
        &state.config.security.csrf_cookie_name,
        &token,
        state.config.auth.cookie_secure,
    );

    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, cookie.parse().unwrap());

    let response = Json(ApiResponse::success(serde_json::json!({
        "token": token
    })));

    Ok((headers, response).into_response())
}

// OIDC authentication handlers

use axum::extract::{Path, Query};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct OidcCallbackQuery {
    code: String,
    state: String,
}

/// Initiate OIDC authentication flow
/// Path: /api/auth/oidc/{provider_name}/authorize
pub async fn oidc_authorize(
    State(state): State<AppState>,
    Path(provider_name): Path<String>,
) -> Result<Redirect, StatusCode> {
    // Find the OIDC provider
    let provider = state
        .config
        .auth
        .providers
        .iter()
        .find(|p| p.name == provider_name && p.provider_type == "oidc")
        .ok_or(StatusCode::NOT_FOUND)?;

    let oidc_config = provider.as_oidc().ok_or(StatusCode::BAD_REQUEST)?;

    // Generate state and nonce for CSRF protection
    let state_value = Uuid::new_v4().to_string();
    let nonce_value = Uuid::new_v4().to_string();

    // Build redirect URI for callback
    let redirect_uri = format!(
        "{}/api/auth/oidc/{}/callback",
        state.config.server.hostname.trim_end_matches('/'),
        provider_name
    );

    // Generate authorization URL
    let auth_url = crate::auth::providers::oidc::get_authorization_url(
        &oidc_config,
        &redirect_uri,
        state_value.clone(),
        nonce_value.clone(),
    )
    .await
    .map_err(|e| {
        tracing::error!("Failed to generate OIDC authorization URL: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Store state in cache for validation (expires in 10 minutes)
    state
        .auth_state_cache
        .write()
        .await
        .insert(state_value.clone(), std::time::Instant::now());

    tracing::info!("Redirecting to OIDC provider: {}", provider_name);

    Ok(Redirect::to(&auth_url))
}

/// Handle OIDC callback from provider
/// Path: /api/auth/oidc/{provider_name}/callback
pub async fn oidc_callback(
    State(state): State<AppState>,
    Path(provider_name): Path<String>,
    Query(params): Query<OidcCallbackQuery>,
) -> Result<Response, StatusCode> {
    tracing::info!("OIDC callback received from provider: {}", provider_name);

    // Find the OIDC provider
    let provider = state
        .config
        .auth
        .providers
        .iter()
        .find(|p| p.name == provider_name && p.provider_type == "oidc")
        .ok_or(StatusCode::NOT_FOUND)?;

    let oidc_config = provider.as_oidc().ok_or(StatusCode::BAD_REQUEST)?;

    // Build redirect URI (must match the one used in authorize)
    let redirect_uri = format!(
        "{}/api/auth/oidc/{}/callback",
        state.config.server.hostname.trim_end_matches('/'),
        provider_name
    );

    // Validate state parameter
    let mut cache = state.auth_state_cache.write().await;
    if let Some(stored_time) = cache.remove(&params.state) {
        // Check if state is not expired (10 minutes)
        if stored_time.elapsed() > std::time::Duration::from_secs(600) {
            tracing::error!("OIDC state expired");
            drop(cache);
            return Ok(create_auth_error_response(
                "Authentication session expired",
                "Your authentication session has expired. Please try again.",
            ));
        }
    } else {
        tracing::error!("OIDC state validation failed: state not found");
        drop(cache);
        return Ok(create_auth_error_response(
            "Authentication failed",
            "Invalid or expired authentication session. Please try again.",
        ));
    }
    drop(cache); // Release lock

    // Exchange code for token and get user info
    let user_info = match crate::auth::providers::oidc::authenticate_oidc(
        &oidc_config,
        &params.code,
        &redirect_uri,
    )
    .await
    {
        Ok(info) => info,
        Err(e) => {
            tracing::error!("OIDC authentication failed: {:?}", e);
            return Ok(create_auth_error_response(
                "Authentication failed",
                &format!("Failed to authenticate with {}: {}", provider_name, e),
            ));
        }
    };

    tracing::info!("OIDC authentication successful for user: {}", user_info.sub);

    // Find or create user
    let username = user_info
        .preferred_username
        .clone()
        .or(user_info.email.clone())
        .unwrap_or(user_info.sub.clone());

    let user_id = find_or_create_external_user(
        &state,
        &username,
        &user_info.email,
        &user_info.name,
        "OIDC",
        &provider_name,
        &user_info.sub, // Use OIDC 'sub' claim as external_subject
    )
    .await?;

    // Update last login timestamp
    update_last_login(&state.db, user_id).await;

    // Create JWT and redirect
    let token = create_jwt(
        user_id,
        &state.config.auth.jwt_secret,
        state.config.auth.jwt_expiration_hours,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(create_jwt_redirect(
        token,
        &state.config.auth.cookie_name,
        state.config.auth.cookie_max_age_days,
        &state.config.auth.cookie_same_site,
        state.config.auth.cookie_secure,
        "/dashboard",
    ))
}

// SAML authentication handlers

#[derive(Deserialize)]
pub struct SamlCallbackForm {
    #[serde(rename = "SAMLResponse")]
    saml_response: String,
    #[serde(rename = "RelayState")]
    relay_state: Option<String>,
}

/// Initiate SAML authentication flow
/// Path: /api/auth/saml/{provider_name}/authorize
pub async fn saml_authorize(
    State(state): State<AppState>,
    Path(provider_name): Path<String>,
) -> Result<Redirect, StatusCode> {
    // Find the SAML provider
    let provider = state
        .config
        .auth
        .providers
        .iter()
        .find(|p| p.name == provider_name && p.provider_type == "saml")
        .ok_or(StatusCode::NOT_FOUND)?;

    let saml_config = provider.as_saml().ok_or(StatusCode::BAD_REQUEST)?;

    // Generate relay state for tracking
    let relay_state = Uuid::new_v4().to_string();

    // Generate authentication URL
    let auth_url = crate::auth::providers::saml::get_authentication_url(&saml_config, &relay_state)
        .await
        .map_err(|e| {
            tracing::error!("Failed to generate SAML authentication URL: {:?}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // Store relay_state in cache for validation (expires in 10 minutes)
    state
        .auth_state_cache
        .write()
        .await
        .insert(relay_state.clone(), std::time::Instant::now());

    tracing::info!("Redirecting to SAML IdP: {}", provider_name);

    Ok(Redirect::to(&auth_url))
}

/// Handle SAML callback from IdP (ACS endpoint)
/// Path: /api/auth/saml/{provider_name}/callback
pub async fn saml_callback(
    State(state): State<AppState>,
    Path(provider_name): Path<String>,
    axum::Form(form): axum::Form<SamlCallbackForm>,
) -> Result<Response, StatusCode> {
    tracing::info!("SAML callback received from IdP: {}", provider_name);

    // Find the SAML provider
    let provider = state
        .config
        .auth
        .providers
        .iter()
        .find(|p| p.name == provider_name && p.provider_type == "saml")
        .ok_or(StatusCode::NOT_FOUND)?;

    let saml_config = provider.as_saml().ok_or(StatusCode::BAD_REQUEST)?;

    // Validate relay_state parameter if provided
    if let Some(relay_state) = &form.relay_state {
        let mut cache = state.auth_state_cache.write().await;
        if let Some(stored_time) = cache.remove(relay_state) {
            // Check if relay_state is not expired (10 minutes)
            if stored_time.elapsed() > std::time::Duration::from_secs(600) {
                tracing::error!("SAML relay_state expired");
                return Err(StatusCode::UNAUTHORIZED);
            }
        } else {
            tracing::error!("SAML relay_state validation failed: state not found");
            return Err(StatusCode::UNAUTHORIZED);
        }
        drop(cache); // Release lock
    }

    // Process SAML response and get user info
    let user_info =
        crate::auth::providers::saml::authenticate_saml(&saml_config, &form.saml_response)
            .await
            .map_err(|e| {
                tracing::error!("SAML authentication failed: {:?}", e);
                StatusCode::UNAUTHORIZED
            })?;

    tracing::info!(
        "SAML authentication successful for user: {}",
        user_info.name_id
    );

    // Find or create user
    let username = user_info
        .username
        .clone()
        .or(user_info.email.clone())
        .unwrap_or(user_info.name_id.clone());

    let user_id = find_or_create_external_user(
        &state,
        &username,
        &user_info.email,
        &user_info.name,
        "SAML",
        &provider_name,
        &user_info.name_id, // Use SAML NameID as external_subject
    )
    .await?;

    // Update last login timestamp
    update_last_login(&state.db, user_id).await;

    // Create JWT and redirect
    let token = create_jwt(
        user_id,
        &state.config.auth.jwt_secret,
        state.config.auth.jwt_expiration_hours,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(create_jwt_redirect(
        token,
        &state.config.auth.cookie_name,
        state.config.auth.cookie_max_age_days,
        &state.config.auth.cookie_same_site,
        state.config.auth.cookie_secure,
        "/dashboard",
    ))
}

/// Create an HTML error response for authentication failures
fn create_auth_error_response(title: &str, message: &str) -> Response {
    let html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{}</title>
    <style>
        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif;
            display: flex;
            justify-content: center;
            align-items: center;
            min-height: 100vh;
            margin: 0;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
        }}
        .error-container {{
            background: white;
            padding: 3rem;
            border-radius: 1rem;
            box-shadow: 0 20px 60px rgba(0,0,0,0.3);
            max-width: 500px;
            text-align: center;
        }}
        h1 {{
            color: #e53e3e;
            margin: 0 0 1rem 0;
            font-size: 2rem;
        }}
        p {{
            color: #4a5568;
            margin: 0 0 2rem 0;
            line-height: 1.6;
        }}
        .retry-button {{
            display: inline-block;
            background: #667eea;
            color: white;
            padding: 0.75rem 2rem;
            border-radius: 0.5rem;
            text-decoration: none;
            font-weight: 600;
            transition: background 0.2s;
        }}
        .retry-button:hover {{
            background: #5a67d8;
        }}
        .icon {{
            font-size: 4rem;
            margin-bottom: 1rem;
        }}
    </style>
</head>
<body>
    <div class="error-container">
        <div class="icon">⚠️</div>
        <h1>{}</h1>
        <p>{}</p>
        <a href="/" class="retry-button">Retry Login</a>
    </div>
</body>
</html>"#,
        title, title, message
    );

    (
        StatusCode::UNAUTHORIZED,
        [("Content-Type", "text/html; charset=utf-8")],
        html,
    )
        .into_response()
}
