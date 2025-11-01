use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Create subdomain request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSubdomainRequest {
    pub subdomain: String,
}

/// Update subdomain rate limit request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSubdomainRateLimitRequest {
    pub rate_limit_enabled: bool,
    pub rate_limit_max_requests: Option<i32>,
    pub rate_limit_window_seconds: Option<i32>,
}

/// Update subdomain response configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSubdomainResponseRequest {
    pub response_status_code: i32,
    pub response_headers: HashMap<String, String>,
    pub response_body: Option<String>,
}
