/// Page title update utility
use std::collections::HashMap;
use uuid::Uuid;

/// Update page title with unread count
pub fn update_page_title(subdomain_unread_counts: &HashMap<Uuid, usize>) {
    if let Some(window) = web_sys::window() {
        if let Some(document) = window.document() {
            // Total unread = sum of all subdomain unread counts
            let total_unread: usize = subdomain_unread_counts.values().sum();

            if total_unread > 0 {
                document.set_title(&format!("({}) Requestation - Dashboard", total_unread));
            } else {
                document.set_title("Requestation - Dashboard");
            }
        }
    }
}
