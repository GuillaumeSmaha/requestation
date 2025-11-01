use serde::{Deserialize, Serialize};

/// Authentication request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// Registration request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub email: Option<String>,
}

/// Auth configuration response (public-facing)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfigResponse {
    pub hostname: String,
    pub capture_mode: super::config::CaptureMode,
    pub jwt_refresh_interval_minutes: i64,
    pub enable_subdomain_configuration: bool,
}

/// Auth provider information (for login page)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthProvider {
    pub name: String,
    pub provider_type: String, // "ldap", "oidc", "saml"
    #[serde(default)]
    pub icon_url: Option<String>, // Optional icon URL for the provider button
}

/// Auth providers response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthProvidersResponse {
    pub enable_username_password_login: bool,
    pub enable_registration: bool,
    pub providers: Vec<AuthProvider>,
}
