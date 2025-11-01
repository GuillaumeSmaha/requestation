use common::{CaptureMode, HttpRequest, Subdomain, User};
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};

/// Dashboard state - all signals in one place
pub struct DashboardState {
    // Authentication
    pub token: ReadSignal<Option<String>>,
    pub set_token: WriteSignal<Option<String>>,
    pub user: ReadSignal<Option<User>>,
    pub set_user: WriteSignal<Option<User>>,

    // Data
    pub subdomains: ReadSignal<Vec<Subdomain>>,
    pub set_subdomains: WriteSignal<Vec<Subdomain>>,
    pub requests: ReadSignal<Vec<HttpRequest>>,
    pub set_requests: WriteSignal<Vec<HttpRequest>>,
    pub selected_subdomain: ReadSignal<Option<uuid::Uuid>>,
    pub set_selected_subdomain: WriteSignal<Option<uuid::Uuid>>,

    // UI State
    pub error: ReadSignal<Option<String>>,
    pub set_error: WriteSignal<Option<String>>,
    pub loading: ReadSignal<bool>,
    pub set_loading: WriteSignal<bool>,
    pub new_request_id: ReadSignal<Option<uuid::Uuid>>,
    pub set_new_request_id: WriteSignal<Option<uuid::Uuid>>,
    pub is_page_visible: ReadSignal<bool>,
    pub set_is_page_visible: WriteSignal<bool>,

    // Modal State
    pub show_delete_modal: ReadSignal<bool>,
    pub set_show_delete_modal: WriteSignal<bool>,
    pub subdomain_to_delete: ReadSignal<Option<(uuid::Uuid, String)>>,
    pub set_subdomain_to_delete: WriteSignal<Option<(uuid::Uuid, String)>>,
    pub show_delete_all_requests_modal: ReadSignal<bool>,
    pub set_show_delete_all_requests_modal: WriteSignal<bool>,
    pub subdomain_to_delete_all_requests: ReadSignal<Option<(uuid::Uuid, String)>>,
    pub set_subdomain_to_delete_all_requests: WriteSignal<Option<(uuid::Uuid, String)>>,
    pub show_response_modal: ReadSignal<bool>,
    pub set_show_response_modal: WriteSignal<bool>,
    pub subdomain_to_configure: ReadSignal<Option<uuid::Uuid>>,
    pub set_subdomain_to_configure: WriteSignal<Option<uuid::Uuid>>,

    // Unread Tracking
    pub subdomain_unread_counts: ReadSignal<HashMap<uuid::Uuid, usize>>,
    pub set_subdomain_unread_counts: WriteSignal<HashMap<uuid::Uuid, usize>>,
    pub flash_subdomain_id: ReadSignal<Option<uuid::Uuid>>,
    pub set_flash_subdomain_id: WriteSignal<Option<uuid::Uuid>>,

    // Request Display State
    pub expanded_headers: ReadSignal<HashSet<uuid::Uuid>>,
    pub set_expanded_headers: WriteSignal<HashSet<uuid::Uuid>>,
    pub prettified_bodies: ReadSignal<HashSet<uuid::Uuid>>,
    pub set_prettified_bodies: WriteSignal<HashSet<uuid::Uuid>>,
    pub expanded_bodies: ReadSignal<HashSet<uuid::Uuid>>,
    pub set_expanded_bodies: WriteSignal<HashSet<uuid::Uuid>>,

    // Copy Feedback
    pub copied_body_id: ReadSignal<Option<uuid::Uuid>>,
    pub set_copied_body_id: WriteSignal<Option<uuid::Uuid>>,
    pub copied_url: ReadSignal<Option<String>>,
    pub set_copied_url: WriteSignal<Option<String>>,
    pub copied_curl_id: ReadSignal<Option<uuid::Uuid>>,
    pub set_copied_curl_id: WriteSignal<Option<uuid::Uuid>>,

    // Config
    pub capture_mode: ReadSignal<CaptureMode>,
    pub set_capture_mode: WriteSignal<CaptureMode>,
    pub hostname: ReadSignal<String>,
    pub set_hostname: WriteSignal<String>,
    pub enable_subdomain_configuration: ReadSignal<bool>,
    pub set_enable_subdomain_configuration: WriteSignal<bool>,

    // Search and Filters
    pub search_query: ReadSignal<String>,
    pub set_search_query: WriteSignal<String>,
    pub filter_method: ReadSignal<Option<String>>,
    pub set_filter_method: WriteSignal<Option<String>>,
    pub filter_has_body: ReadSignal<Option<bool>>,
    pub set_filter_has_body: WriteSignal<Option<bool>>,
    pub filter_has_query: ReadSignal<Option<bool>>,
    pub set_filter_has_query: WriteSignal<Option<bool>>,
    pub show_filters: ReadSignal<bool>,
    pub set_show_filters: WriteSignal<bool>,

    // Theme
    pub dark_mode: ReadSignal<bool>,
    pub set_dark_mode: WriteSignal<bool>,
}

impl DashboardState {
    pub fn new() -> Self {
        let (token, set_token) = signal(None);
        let (user, set_user) = signal(None);
        let (subdomains, set_subdomains) = signal(Vec::new());
        let (requests, set_requests) = signal(Vec::new());
        let (selected_subdomain, set_selected_subdomain) = signal(None);
        let (error, set_error) = signal(None);
        let (loading, set_loading) = signal(false);
        let (new_request_id, set_new_request_id) = signal(None);
        let (is_page_visible, set_is_page_visible) = signal(true);
        let (show_delete_modal, set_show_delete_modal) = signal(false);
        let (subdomain_to_delete, set_subdomain_to_delete) = signal(None);
        let (show_delete_all_requests_modal, set_show_delete_all_requests_modal) = signal(false);
        let (subdomain_to_delete_all_requests, set_subdomain_to_delete_all_requests) = signal(None);
        let (show_response_modal, set_show_response_modal) = signal(false);
        let (subdomain_to_configure, set_subdomain_to_configure) = signal(None);
        let (subdomain_unread_counts, set_subdomain_unread_counts) = signal(HashMap::new());
        let (flash_subdomain_id, set_flash_subdomain_id) = signal(None);
        let (expanded_headers, set_expanded_headers) = signal(HashSet::new());
        let (prettified_bodies, set_prettified_bodies) = signal(HashSet::new());
        let (expanded_bodies, set_expanded_bodies) = signal(HashSet::new());
        let (copied_body_id, set_copied_body_id) = signal(None);
        let (copied_url, set_copied_url) = signal(None);
        let (copied_curl_id, set_copied_curl_id) = signal(None);
        let (capture_mode, set_capture_mode) = signal(CaptureMode::Subdomains);
        let (hostname, set_hostname) = signal("localhost:8080".to_string());
        let (enable_subdomain_configuration, set_enable_subdomain_configuration) = signal(true);
        let (search_query, set_search_query) = signal(String::new());
        let (filter_method, set_filter_method) = signal(None);
        let (filter_has_body, set_filter_has_body) = signal(None);
        let (filter_has_query, set_filter_has_query) = signal(None);
        let (show_filters, set_show_filters) = signal(false);

        // Load dark mode preference from localStorage
        let dark_mode_pref = web_sys::window()
            .and_then(|w| w.local_storage().ok())
            .flatten()
            .and_then(|storage| storage.get_item("dark_mode").ok())
            .flatten()
            .and_then(|v| v.parse::<bool>().ok())
            .unwrap_or(false);
        let (dark_mode, set_dark_mode) = signal(dark_mode_pref);

        Self {
            token,
            set_token,
            user,
            set_user,
            subdomains,
            set_subdomains,
            requests,
            set_requests,
            selected_subdomain,
            set_selected_subdomain,
            error,
            set_error,
            loading,
            set_loading,
            new_request_id,
            set_new_request_id,
            is_page_visible,
            set_is_page_visible,
            show_delete_modal,
            set_show_delete_modal,
            subdomain_to_delete,
            set_subdomain_to_delete,
            show_delete_all_requests_modal,
            set_show_delete_all_requests_modal,
            subdomain_to_delete_all_requests,
            set_subdomain_to_delete_all_requests,
            show_response_modal,
            set_show_response_modal,
            subdomain_to_configure,
            set_subdomain_to_configure,
            subdomain_unread_counts,
            set_subdomain_unread_counts,
            flash_subdomain_id,
            set_flash_subdomain_id,
            expanded_headers,
            set_expanded_headers,
            prettified_bodies,
            set_prettified_bodies,
            expanded_bodies,
            set_expanded_bodies,
            copied_body_id,
            set_copied_body_id,
            copied_url,
            set_copied_url,
            copied_curl_id,
            set_copied_curl_id,
            capture_mode,
            set_capture_mode,
            hostname,
            set_hostname,
            enable_subdomain_configuration,
            set_enable_subdomain_configuration,
            search_query,
            set_search_query,
            filter_method,
            set_filter_method,
            filter_has_body,
            set_filter_has_body,
            filter_has_query,
            set_filter_has_query,
            show_filters,
            set_show_filters,
            dark_mode,
            set_dark_mode,
        }
    }
}

impl Default for DashboardState {
    fn default() -> Self {
        Self::new()
    }
}
