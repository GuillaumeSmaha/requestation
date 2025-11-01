use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// User model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Subdomain model
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Subdomain {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subdomain: String,
    pub response_status_code: i32,
    pub response_headers: HashMap<String, String>,
    pub response_body: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// HTTP request model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpRequest {
    pub id: Uuid,
    pub subdomain_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub method: String,
    pub path: String,
    pub query: Option<String>,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
    pub cookies: HashMap<String, String>,
}

/// Request filter
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RequestFilter {
    pub subdomain_id: Option<Uuid>,
    pub method: Option<String>,
    pub path: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
}
