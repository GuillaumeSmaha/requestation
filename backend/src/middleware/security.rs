use axum::{
    body::Body,
    extract::State,
    http::{Request, Response},
    middleware::Next,
};
use std::sync::Arc;

use crate::config::Config;

/// Middleware to add security headers including Content Security Policy
pub async fn security_headers_middleware(
    State(config): State<Arc<Config>>,
    request: Request<Body>,
    next: Next,
) -> Response<Body> {
    let mut response = next.run(request).await;

    // Add Content Security Policy header if enabled
    if config.security.csp_enabled {
        response.headers_mut().insert(
            axum::http::header::CONTENT_SECURITY_POLICY,
            config
                .security
                .csp_directives
                .parse()
                .unwrap_or_else(|_| "default-src 'self'".parse().unwrap()),
        );
    }

    // Add other security headers
    response.headers_mut().insert(
        axum::http::header::X_CONTENT_TYPE_OPTIONS,
        "nosniff".parse().unwrap(),
    );

    response
        .headers_mut()
        .insert(axum::http::header::X_FRAME_OPTIONS, "DENY".parse().unwrap());

    response.headers_mut().insert(
        axum::http::HeaderName::from_static("x-xss-protection"),
        "1; mode=block".parse().unwrap(),
    );

    response.headers_mut().insert(
        axum::http::HeaderName::from_static("referrer-policy"),
        "strict-origin-when-cross-origin".parse().unwrap(),
    );

    response
}
