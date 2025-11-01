pub mod clipboard;
pub mod curl;
pub mod filters;
pub mod formatters;
pub mod title;

/// Get domain from window location
pub fn get_domain() -> String {
    if let Some(window) = web_sys::window() {
        if let Ok(location) = window.location().host() {
            return location;
        }
    }
    "localhost:3000".to_string()
}
