use axum::{
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, Method, Response, StatusCode},
    middleware::Next,
};
use std::sync::Arc;

use crate::config::Config;

/// Generate a random CSRF token
pub fn generate_csrf_token() -> String {
    use uuid::Uuid;
    // Generate a random UUID and use it as CSRF token
    Uuid::new_v4().to_string()
}

/// CSRF protection middleware using Double Submit Cookie pattern
/// Safe methods (GET, HEAD, OPTIONS) are allowed without CSRF check
/// Unsafe methods (POST, PUT, DELETE, PATCH) require matching CSRF token
pub async fn csrf_middleware(
    State(config): State<Arc<Config>>,
    request: Request<Body>,
    next: Next,
) -> Result<Response<Body>, StatusCode> {
    let method = request.method();
    let headers = request.headers();

    // Skip CSRF check if disabled in config
    if !config.security.csrf_enabled {
        return Ok(next.run(request).await);
    }

    // Safe methods don't need CSRF protection (they should be idempotent)
    if matches!(method, &Method::GET | &Method::HEAD | &Method::OPTIONS) {
        return Ok(next.run(request).await);
    }

    // For unsafe methods (POST, PUT, DELETE, PATCH), verify CSRF token
    let token_from_header = headers
        .get(&config.security.csrf_header_name)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");

    let token_from_cookie = extract_csrf_cookie(headers, &config.security.csrf_cookie_name);

    // Both tokens must exist and match
    if token_from_header.is_empty() || token_from_cookie.is_empty() {
        tracing::warn!(
            "CSRF validation failed: missing token (header: {}, cookie: {})",
            !token_from_header.is_empty(),
            !token_from_cookie.is_empty()
        );
        return Err(StatusCode::FORBIDDEN);
    }

    if token_from_header != token_from_cookie {
        tracing::warn!("CSRF validation failed: token mismatch");
        return Err(StatusCode::FORBIDDEN);
    }

    // CSRF token is valid, proceed with request
    Ok(next.run(request).await)
}

/// Extract CSRF token from Cookie header
fn extract_csrf_cookie(headers: &HeaderMap, cookie_name: &str) -> String {
    if let Some(cookie_header) = headers.get(axum::http::header::COOKIE) {
        if let Ok(cookie_str) = cookie_header.to_str() {
            for cookie in cookie_str.split(';') {
                let parts: Vec<&str> = cookie.trim().splitn(2, '=').collect();
                if parts.len() == 2 && parts[0] == cookie_name {
                    return parts[1].to_string();
                }
            }
        }
    }
    String::new()
}

/// Create a CSRF cookie
pub fn create_csrf_cookie(cookie_name: &str, token: &str, secure: bool) -> String {
    let secure_flag = if secure { "; Secure" } else { "" };
    format!(
        "{}={}; Path=/; SameSite=Strict{}",
        cookie_name, token, secure_flag
    )
}
