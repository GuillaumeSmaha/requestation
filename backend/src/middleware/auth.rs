use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::{AppState, auth::decode_jwt};

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Try to extract token from Authorization header or Cookie
    let token = if let Some(auth_token) = request
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .filter(|t| !t.is_empty())
    {
        // 1. Extract from Authorization header (Bearer token) if present and non-empty
        auth_token
    } else if let Some(cookie_header) = request
        .headers()
        .get("Cookie")
        .and_then(|h| h.to_str().ok())
    {
        // 2. Extract from Cookie header (works for both regular requests and WebSocket)
        let cookie_name = format!("{}=", state.config.auth.cookie_name);
        cookie_header
            .split(';')
            .find_map(|cookie| {
                let cookie = cookie.trim();
                cookie.strip_prefix(&cookie_name)
            })
            .ok_or(StatusCode::UNAUTHORIZED)?
    } else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    // Verify token
    let claims =
        decode_jwt(token, &state.config.auth.jwt_secret).map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Parse user_id
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Insert user_id into request extensions
    request.extensions_mut().insert(user_id);

    Ok(next.run(request).await)
}

// Extractor for user_id from request extensions
pub struct AuthUser(pub Uuid);

impl<S> axum::extract::FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<Uuid>()
            .copied()
            .map(AuthUser)
            .ok_or(StatusCode::UNAUTHORIZED)
    }
}
