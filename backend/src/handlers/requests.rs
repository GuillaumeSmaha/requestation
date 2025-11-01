use axum::{
    Json,
    body::Body,
    extract::{Path, Query, Request, State},
    http::{HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
};
use common::{ApiResponse, HttpRequest, RequestFilter};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{AppState, middleware::subdomain::Subdomain, models::HttpRequestDb};

type SubdomainRecord = (
    uuid::Uuid,
    i32,
    sqlx::types::Json<HashMap<String, String>>,
    Option<String>,
);

/// Capture incoming requests to subdomains (subdomain-based routing)
pub async fn capture_request_subdomain(
    State(state): State<AppState>,
    request: Request,
) -> Result<Response, StatusCode> {
    // Extract subdomain from middleware extension
    let subdomain_ext = request.extensions().get::<Subdomain>().cloned();
    let subdomain = match subdomain_ext {
        Some(Subdomain(Some(sub))) => sub,
        _ => {
            // No subdomain found, this is a request to the main domain
            // Return 404 for non-API routes on main domain
            return Err(StatusCode::NOT_FOUND);
        }
    };

    // Extract request components
    let method = request.method().clone();
    let uri = request.uri().clone();
    let headers = request.headers().clone();

    // Read body with size limit
    let max_size = state.config.limits.max_request_body_size_bytes;
    let body_bytes = axum::body::to_bytes(request.into_body(), max_size)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let body = String::from_utf8_lossy(&body_bytes).to_string();

    // Process the captured request
    process_captured_request(state, subdomain, method, uri, headers, body).await
}

/// Capture incoming requests via path (path-based routing)
/// Format: /capture/<subdomain> or /capture/<subdomain>/*path
pub async fn capture_request_path(
    State(state): State<AppState>,
    Path(full_path): Path<String>,
    request: Request,
) -> Result<Response, StatusCode> {
    // Extract subdomain from the path (first segment after /capture/)
    // Handle cases: "subdomain", "subdomain/", "subdomain/path", etc.
    let subdomain = full_path.split('/').next().unwrap_or("").to_string();

    if subdomain.is_empty() {
        tracing::warn!("Empty subdomain in path: {}", full_path);
        return Err(StatusCode::BAD_REQUEST);
    }

    // Extract request components
    let method = request.method().clone();
    let uri = request.uri().clone();
    let headers = request.headers().clone();

    // Read body with size limit
    let max_size = state.config.limits.max_request_body_size_bytes;
    let body_bytes = axum::body::to_bytes(request.into_body(), max_size)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let body = String::from_utf8_lossy(&body_bytes).to_string();

    // Process the captured request
    process_captured_request(state, subdomain, method, uri, headers, body).await
}

/// Core logic for processing captured requests
async fn process_captured_request(
    state: AppState,
    subdomain: String,
    method: Method,
    uri: axum::http::Uri,
    headers: HeaderMap,
    body: String,
) -> Result<Response, StatusCode> {
    // Find subdomain with response configuration
    let subdomain_record: Option<SubdomainRecord> =
        sqlx::query_as("SELECT id, response_status_code, response_headers, response_body FROM subdomains WHERE subdomain = $1")
            .bind(&subdomain)
            .fetch_optional(&state.db)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let (subdomain_id, response_status, response_headers_json, response_body) =
        match subdomain_record {
            Some((id, status, headers, body)) => (id, status, headers, body),
            None => return Err(StatusCode::OK),
        };

    // Check rate limiting if enabled
    if state.config.limits.rate_limit_enabled {
        let window_seconds = state.config.limits.rate_limit_window_seconds as i64;
        let max_requests = state.config.limits.rate_limit_max_requests as i64;

        // Count requests within the time window
        let recent_count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM http_requests 
             WHERE subdomain_id = $1 
             AND created_at > NOW() - INTERVAL '1 second' * $2",
        )
        .bind(subdomain_id)
        .bind(window_seconds)
        .fetch_one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        if recent_count.0 >= max_requests {
            tracing::warn!(
                "Rate limit exceeded for subdomain {}: {} requests in {} seconds (limit: {})",
                subdomain,
                recent_count.0,
                window_seconds,
                max_requests
            );
            return Ok(Response::builder()
                .status(StatusCode::TOO_MANY_REQUESTS)
                .body(Body::from("Rate limit exceeded"))
                .unwrap());
        }
    }

    // Parse headers
    let mut headers_map = HashMap::new();
    for (key, value) in headers.iter() {
        if let Ok(value_str) = value.to_str() {
            headers_map.insert(key.to_string(), value_str.to_string());
        }
    }

    // Parse cookies (simplified)
    let mut cookies_map = HashMap::new();
    if let Some(cookie_header) = headers.get("cookie") {
        if let Ok(cookie_str) = cookie_header.to_str() {
            for cookie in cookie_str.split(';') {
                let parts: Vec<&str> = cookie.trim().splitn(2, '=').collect();
                if parts.len() == 2 {
                    cookies_map.insert(parts[0].to_string(), parts[1].to_string());
                }
            }
        }
    }

    // Store request
    let request_id = Uuid::new_v4();
    let path = uri.path().to_string();
    let query = uri.query().map(|q| q.to_string());
    let method_str = method.to_string();

    sqlx::query(
        "INSERT INTO http_requests (id, subdomain_id, method, path, query, headers, body, cookies) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(request_id)
    .bind(subdomain_id)
    .bind(&method_str)
    .bind(&path)
    .bind(&query)
    .bind(sqlx::types::Json(&headers_map))
    .bind(if body.is_empty() { None } else { Some(&body) })
    .bind(sqlx::types::Json(&cookies_map))
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Broadcast new request via WebSocket
    let http_request = common::HttpRequest {
        id: request_id,
        subdomain_id,
        created_at: chrono::Utc::now(),
        method: method_str.clone(),
        path: path.clone(),
        query: query.clone(),
        headers: headers_map.clone(),
        body: if body.is_empty() {
            None
        } else {
            Some(body.clone())
        },
        cookies: cookies_map.clone(),
    };

    let notification = common::websocket::WsMessage::NewRequest {
        subdomain_id,
        request_id,
        request: http_request,
    };

    if let Ok(json) = serde_json::to_string(&notification) {
        let _ = state.request_tx.send(json);
    }

    // Build response - use custom configuration only if enabled
    let (status_code, custom_headers, body_content) =
        if state.config.auth.enable_subdomain_configuration {
            // Use custom subdomain response configuration
            let status = StatusCode::from_u16(response_status as u16).unwrap_or(StatusCode::OK);
            let headers = response_headers_json.0;
            let body = response_body.unwrap_or_default();
            (status, headers, body)
        } else {
            // Configuration disabled: always return 200 OK with no custom headers or body
            (StatusCode::OK, HashMap::new(), String::new())
        };

    let mut response = Response::builder().status(status_code);

    // Add custom headers (only if configuration is enabled)
    for (key, value) in custom_headers.iter() {
        if let Ok(header_name) = axum::http::HeaderName::from_bytes(key.as_bytes()) {
            if let Ok(header_value) = axum::http::HeaderValue::from_str(value) {
                response = response.header(header_name, header_value);
            }
        }
    }

    Ok(response
        .body(Body::from(body_content))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()))
}

pub async fn list_requests(
    State(state): State<AppState>,
    user_id: Uuid,
    Query(filter): Query<RequestFilter>,
) -> Result<Json<ApiResponse<Vec<HttpRequest>>>, StatusCode> {
    // Build query based on filter
    let mut query_str = String::from(
        "SELECT r.* FROM http_requests r 
         JOIN subdomains s ON r.subdomain_id = s.id 
         WHERE s.user_id = $1",
    );

    let mut param_count = 1;

    if filter.subdomain_id.is_some() {
        param_count += 1;
        query_str.push_str(&format!(" AND r.subdomain_id = ${}", param_count));
    }

    if filter.method.is_some() {
        param_count += 1;
        query_str.push_str(&format!(" AND r.method = ${}", param_count));
    }

    if filter.path.is_some() {
        param_count += 1;
        query_str.push_str(&format!(" AND r.path LIKE ${}", param_count));
    }

    if filter.start_time.is_some() {
        param_count += 1;
        query_str.push_str(&format!(" AND r.created_at >= ${}", param_count));
    }

    if filter.end_time.is_some() {
        param_count += 1;
        query_str.push_str(&format!(" AND r.created_at <= ${}", param_count));
    }

    query_str.push_str(" ORDER BY r.created_at DESC LIMIT 1000");

    let mut query = sqlx::query_as::<_, HttpRequestDb>(&query_str).bind(user_id);

    if let Some(subdomain_id) = filter.subdomain_id {
        query = query.bind(subdomain_id);
    }
    if let Some(method) = filter.method {
        query = query.bind(method);
    }
    if let Some(path) = filter.path {
        query = query.bind(format!("%{}%", path));
    }
    if let Some(start_time) = filter.start_time {
        query = query.bind(start_time);
    }
    if let Some(end_time) = filter.end_time {
        query = query.bind(end_time);
    }

    let requests = query
        .fetch_all(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let requests: Vec<HttpRequest> = requests.into_iter().map(|r| r.into()).collect();
    Ok(Json(ApiResponse::success(requests)))
}

pub async fn delete_request(
    State(state): State<AppState>,
    user_id: Uuid,
    Path(request_id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    // Verify ownership through subdomain
    sqlx::query(
        "DELETE FROM http_requests 
         WHERE id = $1 
         AND subdomain_id IN (SELECT id FROM subdomains WHERE user_id = $2)",
    )
    .bind(request_id)
    .bind(user_id)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(ApiResponse::success(())))
}

pub async fn delete_all_requests(
    State(state): State<AppState>,
    user_id: Uuid,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    sqlx::query(
        "DELETE FROM http_requests 
         WHERE subdomain_id IN (SELECT id FROM subdomains WHERE user_id = $1)",
    )
    .bind(user_id)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(ApiResponse::success(())))
}

pub async fn delete_subdomain_all_requests(
    State(state): State<AppState>,
    user_id: Uuid,
    Path(subdomain_id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    // Verify ownership
    let subdomain: Option<(uuid::Uuid,)> =
        sqlx::query_as("SELECT id FROM subdomains WHERE id = $1 AND user_id = $2")
            .bind(subdomain_id)
            .bind(user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if subdomain.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    sqlx::query("DELETE FROM http_requests WHERE subdomain_id = $1")
        .bind(subdomain_id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(ApiResponse::success(())))
}
