//! Frontend configuration constants
//!
//! This module contains configurable constants for the frontend UI behavior.

/// Maximum body length to display before truncating (in characters)
///
/// Request bodies larger than this will be automatically truncated and show
/// an "Expand" button to view the full content.
///
/// Default: 256 characters
///
/// Adjust this value based on your needs:
/// - Lower values (e.g., 256) for faster rendering with large requests
/// - Higher values (e.g., 1000) to show more content by default
pub const MAX_BODY_LENGTH_BEFORE_EXPAND: usize = 256;

/// CSRF token header name
///
/// This header is sent with POST/PUT/DELETE/PATCH requests to protect against
/// Cross-Site Request Forgery attacks.
///
/// Default: "X-Requestation-CSRF-Token"
///
/// Must match the backend configuration: `security.csrf_header_name`
pub const CSRF_HEADER_NAME: &str = "X-Requestation-CSRF-Token";

/// CSRF token cookie name
///
/// This cookie is set by the backend and contains the CSRF token.
/// The frontend reads this value to include in the CSRF header.
///
/// Default: "requestation_csrf_token"
///
/// Must match the backend configuration: `security.csrf_cookie_name`
///
/// Note: Currently unused but reserved for future cookie-reading functionality
#[allow(dead_code)]
pub const CSRF_COOKIE_NAME: &str = "requestation_csrf_token";
