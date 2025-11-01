use common::CaptureMode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub auth: AuthConfig,
    pub limits: LimitsConfig,
    pub security: SecurityConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub hostname: String,
    pub address: String,
    pub port: u16,
    pub capture_mode: CaptureMode,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiration_hours: i64,
    pub jwt_refresh_interval_minutes: i64,
    pub cookie_name: String,
    pub cookie_max_age_days: i32,
    pub cookie_secure: bool,
    pub cookie_same_site: String,
    pub enable_username_password_login: bool,
    pub enable_registration: bool,
    pub enable_subdomain_configuration: bool,
    #[serde(default)]
    pub providers: Vec<AuthProvider>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthProvider {
    pub name: String,
    #[serde(rename = "type")]
    pub provider_type: String,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(flatten)]
    pub config: serde_json::Value,
}

impl AuthProvider {
    pub fn as_oidc(&self) -> Option<AuthOidcConfig> {
        serde_json::from_value(self.config.clone()).ok()
    }

    pub fn as_ldap(&self) -> Option<AuthLdapConfig> {
        serde_json::from_value(self.config.clone()).ok()
    }

    pub fn as_saml(&self) -> Option<AuthSamlConfig> {
        serde_json::from_value(self.config.clone()).ok()
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AuthOidcConfig {
    pub issuer_url: String,
    pub client_id: String,
    pub client_secret: String,
    #[serde(default)]
    pub scopes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AuthLdapConfig {
    pub host: String,
    pub port: u16,
    pub tls_enabled: bool,
    pub tls_skip_verify: bool,
    pub tls_ca_file: Option<String>,
    pub bind_dn: String,
    pub bind_password: String,
    pub user_base_dn: String,
    pub user_filter: String, // e.g., "(uid={username})"
    pub email_attribute: Option<String>,
    pub group_base_dn: Option<String>,
    pub group_filter: Option<String>,
    pub group_required: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AuthSamlConfig {
    pub metadata_url: String,
    pub sp_entity_id: String,
    pub sp_acs_url: String,
    pub sp_certificate_file: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LimitsConfig {
    pub max_subdomains_per_user: i64,
    pub cleanup_request_retention_hours: i64,
    pub cleanup_interval_seconds: u64,
    pub rate_limit_enabled: bool,
    pub rate_limit_max_requests: u32,
    pub rate_limit_window_seconds: u64,
    pub max_request_body_size_bytes: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SecurityConfig {
    pub cors_allow_origins: Vec<String>,
    pub csp_enabled: bool,
    pub csp_directives: String,
    pub csrf_enabled: bool,
    pub csrf_cookie_name: String,
    pub csrf_header_name: String,
}

impl Config {
    pub fn load() -> Result<Self, config::ConfigError> {
        // Load .env file if it exists
        dotenvy::dotenv().ok();

        // Allow config path to be specified via APP_CONFIG_PATH env var
        // Defaults to "config" which looks for config.toml in current directory
        let config_path = std::env::var("APP_CONFIG_PATH").unwrap_or_else(|_| "config".to_string());

        let config = config::Config::builder()
            .add_source(config::File::with_name(&config_path).required(false))
            .add_source(config::Environment::with_prefix("APP").separator("__"))
            .set_default("server.hostname", "localhost")?
            .set_default("server.address", "0.0.0.0")?
            .set_default("server.port", 3000)?
            .set_default("server.capture_mode", "all")?
            .set_default("database.max_connections", 10)?
            .set_default("auth.jwt_expiration_hours", 1)?
            .set_default("auth.jwt_refresh_interval_minutes", 5)?
            .set_default("auth.cookie_name", "requestation_auth_token")?
            .set_default("auth.cookie_max_age_days", 30)?
            .set_default("auth.cookie_secure", false)?
            .set_default("auth.cookie_same_site", "Strict")?
            .set_default("auth.enable_username_password_login", true)?
            .set_default("auth.enable_registration", true)?
            .set_default("auth.enable_subdomain_configuration", true)?
            .set_default("limits.max_subdomains_per_user", 1)?
            .set_default("limits.cleanup_request_retention_hours", 1)?
            .set_default("limits.cleanup_interval_seconds", 300)?
            .set_default("limits.rate_limit_enabled", false)?
            .set_default("limits.rate_limit_max_requests", 100)?
            .set_default("limits.rate_limit_window_seconds", 60)?
            .set_default("limits.max_request_body_size_bytes", 10 * 1024 * 1024)? // 10 MB
            .set_default("security.cors_allow_origins", vec!["http://localhost:8080"])?
            .set_default("security.csp_enabled", true)?
            .set_default(
                "security.csp_directives",
                "default-src 'self'; script-src 'self' 'unsafe-inline' 'unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: https:; font-src 'self' data:; connect-src 'self' ws: wss:; frame-ancestors 'none'; base-uri 'self'; form-action 'self'"
            )?
            .set_default("security.csrf_enabled", true)?
            .set_default("security.csrf_cookie_name", "requestation_csrf_token")?
            .set_default("security.csrf_header_name", "X-Requestation-CSRF-Token")?
            .build()?;

        config.try_deserialize()
    }
}
