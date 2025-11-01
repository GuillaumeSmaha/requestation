use axum::{
    Json,
    http::{HeaderMap, StatusCode, header::SET_COOKIE},
    response::{IntoResponse, Redirect, Response},
};
use common::ApiResponse;
use uuid::Uuid;

/// Helper to create a success response
pub fn success_response<T>(data: T) -> Result<Json<ApiResponse<T>>, StatusCode> {
    Ok(Json(ApiResponse::success(data)))
}

/// Helper to create an error response
pub fn error_response<T>(message: impl Into<String>) -> Result<Json<ApiResponse<T>>, StatusCode> {
    Ok(Json(ApiResponse::error(message.into())))
}

/// Create an HTTP-only authentication cookie
pub fn create_auth_cookie(
    cookie_name: &str,
    token: &str,
    max_age_days: i32,
    same_site: &str,
    secure: bool,
) -> String {
    let secure_flag = if secure { "; Secure" } else { "" };
    format!(
        "{}={}; Path=/; HttpOnly; SameSite={}; Max-Age={}{}",
        cookie_name,
        token,
        same_site,
        max_age_days * 24 * 60 * 60,
        secure_flag
    )
}

/// Create a response with JWT cookie and JSON body
pub fn create_jwt_response<T>(
    token: String,
    cookie_name: &str,
    max_age_days: i32,
    same_site: &str,
    secure: bool,
    data: T,
) -> Response
where
    T: serde::Serialize,
{
    let cookie = create_auth_cookie(cookie_name, &token, max_age_days, same_site, secure);
    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, cookie.parse().unwrap());
    (headers, Json(ApiResponse::success(data))).into_response()
}

/// Create a cookie clearing response
pub fn create_logout_cookie(cookie_name: &str) -> String {
    format!(
        "{}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0",
        cookie_name
    )
}

/// Create a response with JWT cookie and redirect
pub fn create_jwt_redirect(
    token: String,
    cookie_name: &str,
    max_age_days: i32,
    same_site: &str,
    secure: bool,
    redirect_to: &str,
) -> Response {
    let cookie = create_auth_cookie(cookie_name, &token, max_age_days, same_site, secure);
    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, cookie.parse().unwrap());
    (headers, Redirect::to(redirect_to)).into_response()
}

/// Update user's last login timestamp
pub async fn update_last_login(db: &sqlx::PgPool, user_id: Uuid) {
    if let Err(e) = sqlx::query("UPDATE users SET last_login_at = NOW() WHERE id = $1")
        .bind(user_id)
        .execute(db)
        .await
    {
        tracing::error!("Failed to update last_login_at for user {}: {}", user_id, e);
    }
}
