//! Clipboard utility functions

/// Copy text to clipboard using JavaScript navigator.clipboard API
/// Properly escapes backticks and backslashes for template literals
pub fn copy_to_clipboard(text: String) {
    if let Some(_window) = web_sys::window() {
        // Escape backticks and backslashes for template literal
        let escaped = text.replace("\\", "\\\\").replace("`", "\\`");
        let _ = js_sys::eval(&format!("navigator.clipboard.writeText(`{}`);", escaped));
    }
}
