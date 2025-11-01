use chrono::{DateTime, Utc};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct UserDb {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub password_hash: Option<String>,
    pub auth_provider: String,
    pub external_subject: Option<String>,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct SubdomainDb {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subdomain: String,
    pub response_status_code: i32,
    pub response_headers: sqlx::types::Json<HashMap<String, String>>,
    pub response_body: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct HttpRequestDb {
    pub id: Uuid,
    pub subdomain_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub method: String,
    pub path: String,
    pub query: Option<String>,
    pub headers: sqlx::types::Json<HashMap<String, String>>,
    pub body: Option<String>,
    pub cookies: sqlx::types::Json<HashMap<String, String>>,
}

impl From<UserDb> for common::User {
    fn from(user: UserDb) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
        }
    }
}

impl From<SubdomainDb> for common::Subdomain {
    fn from(subdomain: SubdomainDb) -> Self {
        Self {
            id: subdomain.id,
            user_id: subdomain.user_id,
            subdomain: subdomain.subdomain,
            response_status_code: subdomain.response_status_code,
            response_headers: subdomain.response_headers.0,
            response_body: subdomain.response_body,
            created_at: subdomain.created_at,
        }
    }
}

impl From<HttpRequestDb> for common::HttpRequest {
    fn from(request: HttpRequestDb) -> Self {
        Self {
            id: request.id,
            subdomain_id: request.subdomain_id,
            created_at: request.created_at,
            method: request.method,
            path: request.path,
            query: request.query,
            headers: request.headers.0,
            body: request.body,
            cookies: request.cookies.0,
        }
    }
}
