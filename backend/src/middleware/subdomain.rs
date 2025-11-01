use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};

use crate::AppState;

/// Extension to store the extracted subdomain
#[derive(Clone, Debug)]
pub struct Subdomain(pub Option<String>);

/// Middleware to extract subdomain from Host header
pub async fn extract_subdomain_middleware(
    State(_state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Get the Host header
    let host = request
        .headers()
        .get("host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");

    // Remove port if present
    let host_without_port = host.split(':').next().unwrap_or(host);

    // Extract subdomain
    // Format: subdomain.myapp.com -> extract "subdomain"
    // If it's just "myapp.com" or "localhost", subdomain is None
    let subdomain = extract_subdomain_from_host(host_without_port);

    // Insert subdomain into request extensions
    request.extensions_mut().insert(Subdomain(subdomain));

    Ok(next.run(request).await)
}

/// Middleware to ensure API routes are only accessible on main domain (no subdomain)
pub async fn api_main_domain_only_middleware(
    State(_state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Check if subdomain exists
    let subdomain_ext = request.extensions().get::<Subdomain>().cloned();

    match subdomain_ext {
        Some(Subdomain(Some(_))) => {
            // Subdomain present - API routes should not be accessible
            Err(StatusCode::NOT_FOUND)
        }
        _ => {
            // No subdomain - allow API access on main domain
            Ok(next.run(request).await)
        }
    }
}

/// Middleware to ensure subdomain routes only work on subdomains (not main domain)
pub async fn subdomain_only_middleware(
    State(_state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Check if subdomain exists
    let subdomain_ext = request.extensions().get::<Subdomain>().cloned();

    match subdomain_ext {
        Some(Subdomain(Some(_))) => {
            // Subdomain present - allow capture
            Ok(next.run(request).await)
        }
        _ => {
            // No subdomain - return 404 for non-API routes on main domain
            Err(StatusCode::NOT_FOUND)
        }
    }
}

/// Extract subdomain from host
/// Examples:
/// - "happy-ocean-run-crimson.myapp.com" -> Some("happy-ocean-run-crimson")
/// - "myapp.com" -> None
/// - "localhost" -> None
/// - "happy-ocean-run-crimson.localhost" -> Some("happy-ocean-run-crimson")
fn extract_subdomain_from_host(host: &str) -> Option<String> {
    let parts: Vec<&str> = host.split('.').collect();

    // If we have at least 2 parts (subdomain.domain or subdomain.localhost)
    if parts.len() >= 2 {
        // Check if it's not just the base domain
        let potential_subdomain = parts[0];

        // Don't treat common base domains as subdomains
        if potential_subdomain == "www" || potential_subdomain == "localhost" || parts.len() < 2 {
            return None;
        }

        // If it looks like a subdomain (contains hyphens for our 4-word format)
        // or if it's on localhost with a subdomain
        if potential_subdomain.contains('-')
            || (parts.len() >= 2 && parts[parts.len() - 1] == "localhost")
        {
            return Some(potential_subdomain.to_string());
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_subdomain_from_valid_hosts() {
        // Test with production domain
        assert_eq!(
            extract_subdomain_from_host("happy-ocean-run-crimson.myapp.com"),
            Some("happy-ocean-run-crimson".to_string()),
            "Should extract subdomain from production domain"
        );

        // Test with localhost
        assert_eq!(
            extract_subdomain_from_host("happy-ocean-run-crimson.localhost"),
            Some("happy-ocean-run-crimson".to_string()),
            "Should extract subdomain from localhost"
        );

        // Test with multiple levels
        assert_eq!(
            extract_subdomain_from_host("test-subdomain.app.example.com"),
            Some("test-subdomain".to_string()),
            "Should extract first subdomain from multi-level domain"
        );
    }

    #[test]
    fn test_extract_subdomain_rejects_invalid_hosts() {
        // No subdomain - just base domain
        assert_eq!(
            extract_subdomain_from_host("myapp.com"),
            None,
            "Should return None for base domain without subdomain"
        );

        // No subdomain - just localhost
        assert_eq!(
            extract_subdomain_from_host("localhost"),
            None,
            "Should return None for localhost without subdomain"
        );

        // Reserved subdomain 'www'
        assert_eq!(
            extract_subdomain_from_host("www.myapp.com"),
            None,
            "Should return None for 'www' subdomain"
        );

        // Reserved subdomain 'api'
        assert_eq!(
            extract_subdomain_from_host("api.myapp.com"),
            None,
            "Should return None for 'api' subdomain"
        );

        // Reserved subdomain 'admin'
        assert_eq!(
            extract_subdomain_from_host("admin.myapp.com"),
            None,
            "Should return None for 'admin' subdomain"
        );
    }

    #[test]
    fn test_extract_subdomain_handles_edge_cases() {
        // Empty string
        assert_eq!(
            extract_subdomain_from_host(""),
            None,
            "Should return None for empty string"
        );

        // Single word (no dots)
        assert_eq!(
            extract_subdomain_from_host("subdomain"),
            None,
            "Should return None for single word without dots"
        );

        // IP address
        assert_eq!(
            extract_subdomain_from_host("192.168.1.1"),
            None,
            "Should return None for IP address"
        );

        // Port included (should still work)
        assert_eq!(
            extract_subdomain_from_host("test-sub.localhost:3000"),
            Some("test-sub".to_string()),
            "Should extract subdomain even with port"
        );
    }

    #[test]
    fn test_extract_subdomain_case_sensitivity() {
        // Subdomains should be case-insensitive in DNS
        assert_eq!(
            extract_subdomain_from_host("Test-Subdomain.myapp.com"),
            Some("Test-Subdomain".to_string()),
            "Should preserve case of subdomain"
        );

        // But reserved words should be case-insensitive
        assert_eq!(
            extract_subdomain_from_host("WWW.myapp.com"),
            None,
            "Should reject 'WWW' (uppercase) as reserved"
        );

        assert_eq!(
            extract_subdomain_from_host("Api.myapp.com"),
            None,
            "Should reject 'Api' (mixed case) as reserved"
        );
    }
}
