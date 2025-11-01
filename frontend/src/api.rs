use crate::config::CSRF_HEADER_NAME;
use common::{
    ApiResponse, AuthConfigResponse, AuthProvidersResponse, HttpRequest, LoginRequest,
    RegisterRequest, Subdomain, UpdateSubdomainResponseRequest, User,
};
use gloo_net::http::Request;
use std::cell::RefCell;
use web_sys::RequestCredentials;

// Thread-local storage for CSRF token
thread_local! {
    static CSRF_TOKEN: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Get the current CSRF token
fn get_csrf_token() -> Option<String> {
    CSRF_TOKEN.with(|token| token.borrow().clone())
}

/// Set the CSRF token
fn set_csrf_token(token: String) {
    CSRF_TOKEN.with(|t| *t.borrow_mut() = Some(token));
}

/// Helper function to handle API responses
async fn handle_response<T>(response: gloo_net::http::Response) -> Result<T, String>
where
    T: serde::de::DeserializeOwned,
{
    let result: ApiResponse<T> = response
        .json()
        .await
        .map_err(|e| format!("Parse error: {:?}", e))?;

    if result.success {
        result.data.ok_or_else(|| "No data in response".to_string())
    } else {
        Err(result.error.unwrap_or_else(|| "Unknown error".to_string()))
    }
}

/// Helper function to handle API responses for unit type ()
async fn handle_unit_response(response: gloo_net::http::Response) -> Result<(), String> {
    let result: ApiResponse<()> = response
        .json()
        .await
        .map_err(|e| format!("Parse error: {:?}", e))?;

    if result.success {
        Ok(())
    } else {
        Err(result.error.unwrap_or_else(|| "Unknown error".to_string()))
    }
}

/// Helper for GET requests with credentials
async fn get_request<T>(url: &str) -> Result<T, String>
where
    T: serde::de::DeserializeOwned,
{
    let response = Request::get(url)
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| format!("Network error: {:?}", e))?;

    handle_response(response).await
}

/// Helper for POST requests with credentials and CSRF token
async fn post_request<T, B>(url: &str, body: Option<&B>) -> Result<T, String>
where
    T: serde::de::DeserializeOwned,
    B: serde::Serialize,
{
    let mut request = Request::post(url).credentials(RequestCredentials::Include);

    // Add CSRF token header if available
    if let Some(token) = get_csrf_token() {
        request = request.header(CSRF_HEADER_NAME, &token);
    }

    let response = if let Some(b) = body {
        request
            .json(b)
            .map_err(|e| format!("Request error: {:?}", e))?
            .send()
            .await
            .map_err(|e| format!("Network error: {:?}", e))?
    } else {
        request
            .send()
            .await
            .map_err(|e| format!("Network error: {:?}", e))?
    };

    handle_response(response).await
}

/// Helper for DELETE requests with credentials and CSRF token (for unit type)
async fn api_delete(url: &str) -> Result<(), String> {
    let mut request = Request::delete(url).credentials(RequestCredentials::Include);

    // Add CSRF token header if available
    if let Some(token) = get_csrf_token() {
        request = request.header(CSRF_HEADER_NAME, &token);
    }

    let response = request
        .send()
        .await
        .map_err(|e| format!("Network error: {:?}", e))?;

    handle_unit_response(response).await
}

/// Helper for PUT requests with credentials and CSRF token
async fn put_request<T, B>(url: &str, body: &B) -> Result<T, String>
where
    T: serde::de::DeserializeOwned,
    B: serde::Serialize,
{
    let mut request = Request::put(url).credentials(RequestCredentials::Include);

    // Add CSRF token header if available
    if let Some(token) = get_csrf_token() {
        request = request.header(CSRF_HEADER_NAME, &token);
    }

    let response = request
        .json(body)
        .map_err(|e| format!("Request error: {:?}", e))?
        .send()
        .await
        .map_err(|e| format!("Network error: {:?}", e))?;

    handle_response(response).await
}

/// Fetch and store CSRF token from the server
pub async fn fetch_csrf_token() -> Result<(), String> {
    #[derive(serde::Deserialize)]
    struct CsrfTokenResponse {
        token: String,
    }

    let response: CsrfTokenResponse = get_request("/api/auth/csrf-token").await?;
    set_csrf_token(response.token);
    Ok(())
}

pub async fn register(
    username: String,
    password: String,
    email: Option<String>,
) -> Result<String, String> {
    let payload = RegisterRequest {
        username,
        password,
        email,
    };
    post_request("/api/auth/register", Some(&payload)).await
}

pub async fn logout() -> Result<(), String> {
    post_request::<String, ()>("/api/auth/logout", None).await?;
    Ok(())
}

pub async fn refresh_token() -> Result<(), String> {
    post_request::<String, ()>("/api/auth/refresh", None).await?;
    Ok(())
}

pub async fn login(username: String, password: String) -> Result<String, String> {
    let payload = LoginRequest { username, password };
    post_request("/api/auth/login", Some(&payload)).await
}

#[allow(dead_code)]
pub async fn get_me() -> Result<User, String> {
    get_request("/api/auth/me").await
}

pub async fn list_subdomains() -> Result<Vec<Subdomain>, String> {
    get_request("/api/subdomains").await
}

pub async fn create_subdomain() -> Result<Subdomain, String> {
    post_request::<Subdomain, ()>("/api/subdomains", None).await
}

pub async fn list_requests() -> Result<Vec<HttpRequest>, String> {
    get_request("/api/requests").await
}

pub async fn delete_request(request_id: uuid::Uuid) -> Result<(), String> {
    api_delete(&format!("/api/requests/{}", request_id)).await
}

pub async fn delete_subdomain(subdomain_id: uuid::Uuid) -> Result<(), String> {
    api_delete(&format!("/api/subdomains/{}", subdomain_id)).await
}

pub async fn delete_subdomain_all_requests(subdomain_id: uuid::Uuid) -> Result<(), String> {
    api_delete(&format!("/api/subdomains/{}/requests", subdomain_id)).await
}

pub async fn get_config() -> Result<AuthConfigResponse, String> {
    get_request("/api/config").await
}

pub async fn get_auth_providers() -> Result<AuthProvidersResponse, String> {
    // This endpoint doesn't require authentication
    let response = Request::get("/api/auth/providers")
        .send()
        .await
        .map_err(|e| format!("Network error: {:?}", e))?;

    handle_response(response).await
}

pub async fn update_subdomain_response(
    subdomain_id: uuid::Uuid,
    payload: UpdateSubdomainResponseRequest,
) -> Result<Subdomain, String> {
    put_request(
        &format!("/api/subdomains/{}/response", subdomain_id),
        &payload,
    )
    .await
}
