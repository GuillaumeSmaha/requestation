/// Effects for dashboard - all Effect::new blocks organized here
use crate::{api, websocket};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::NavigateOptions;

use super::state::DashboardState;
use super::utils::title::update_page_title;

/// Setup authentication check effect
pub fn setup_auth_check(
    state: &DashboardState,
    navigate: impl Fn(&str, NavigateOptions) + Clone + 'static,
) {
    let set_token = state.set_token;
    let set_user = state.set_user;

    Effect::new(move |_| {
        let nav = navigate.clone();
        spawn_local(async move {
            // Try to fetch user data to verify authentication
            match api::get_me().await {
                Ok(user) => {
                    // Authenticated - set token and user info
                    set_token.set(Some("authenticated".to_string()));
                    set_user.set(Some(user));

                    // Fetch CSRF token for protected requests
                    if let Err(e) = api::fetch_csrf_token().await {
                        leptos::logging::warn!("Failed to fetch CSRF token: {}", e);
                    } else {
                        // CSRF token fetched successfully - now start token refresh
                        start_token_refresh_loop();
                    }
                }
                Err(_) => {
                    // Not authenticated - redirect to login
                    nav("/login", NavigateOptions::default());
                }
            }
        });
    });
}

/// Setup config loading effect
pub fn setup_config_loading(state: &DashboardState) {
    let set_capture_mode = state.set_capture_mode;
    let set_hostname = state.set_hostname;
    let set_enable_subdomain_configuration = state.set_enable_subdomain_configuration;

    Effect::new(move |_| {
        spawn_local(async move {
            if let Ok(config) = api::get_config().await {
                set_capture_mode.set(config.capture_mode);
                set_hostname.set(config.hostname);
                set_enable_subdomain_configuration.set(config.enable_subdomain_configuration);
            }
        });
    });
}

/// Setup subdomain loading effect
pub fn setup_subdomain_loading(state: &DashboardState) {
    let token = state.token;
    let set_subdomains = state.set_subdomains;
    let set_error = state.set_error;

    Effect::new(move |_| {
        if token.get().is_some() {
            spawn_local(async move {
                match api::list_subdomains().await {
                    Ok(subs) => set_subdomains.set(subs),
                    Err(e) => set_error.set(Some(e)),
                }
            });
        }
    });
}

/// Setup request loading effect
pub fn setup_request_loading(state: &DashboardState) {
    let token = state.token;
    let selected_subdomain = state.selected_subdomain;
    let set_requests = state.set_requests;
    let set_error = state.set_error;

    Effect::new(move |_| {
        if token.get().is_some() {
            // Capture the selected subdomain value before entering async context
            let subdomain_filter = selected_subdomain.get_untracked();
            spawn_local(async move {
                match api::list_requests().await {
                    Ok(reqs) => {
                        // Filter by selected subdomain if any
                        if let Some(subdomain_id) = subdomain_filter {
                            let filtered: Vec<_> = reqs
                                .into_iter()
                                .filter(|r| r.subdomain_id == subdomain_id)
                                .collect();
                            set_requests.set(filtered);
                        } else {
                            set_requests.set(reqs);
                        }
                    }
                    Err(e) => set_error.set(Some(e)),
                }
            });
        }
    });
}

/// Setup page visibility tracking effect
pub fn setup_visibility_tracking(state: &DashboardState) {
    let set_is_page_visible = state.set_is_page_visible;
    let selected_subdomain = state.selected_subdomain;
    let subdomain_unread_counts = state.subdomain_unread_counts;
    let set_subdomain_unread_counts = state.set_subdomain_unread_counts;

    Effect::new(move |_| {
        if let Some(window) = web_sys::window() {
            if let Some(document) = window.document() {
                use wasm_bindgen::JsCast;
                use wasm_bindgen::closure::Closure;

                let callback = Closure::wrap(Box::new(move |_: web_sys::Event| {
                    if let Some(window) = web_sys::window() {
                        if let Some(document) = window.document() {
                            let is_visible = !document.hidden();
                            set_is_page_visible.set(is_visible);

                            // When page becomes visible, clear unread for what user is viewing
                            if is_visible {
                                if let Some(selected_id) = selected_subdomain.get_untracked() {
                                    // Viewing specific subdomain - clear only that one
                                    set_subdomain_unread_counts.update(|counts| {
                                        counts.remove(&selected_id);
                                    });
                                } else {
                                    // Viewing "All requests" - clear all unread counts
                                    set_subdomain_unread_counts
                                        .set(std::collections::HashMap::new());
                                }
                                update_page_title(&subdomain_unread_counts.get_untracked());
                            }
                        }
                    }
                }) as Box<dyn FnMut(_)>);

                let _ = document.add_event_listener_with_callback(
                    "visibilitychange",
                    callback.as_ref().unchecked_ref(),
                );
                callback.forget();
            }
        }
    });
}

/// Setup WebSocket connection effect
pub fn setup_websocket(state: &DashboardState) {
    let token = state.token;
    let set_subdomains = state.set_subdomains;
    let set_requests = state.set_requests;
    let set_new_request_id = state.set_new_request_id;
    let is_page_visible = state.is_page_visible;
    let selected_subdomain = state.selected_subdomain;
    let subdomain_unread_counts = state.subdomain_unread_counts;
    let set_subdomain_unread_counts = state.set_subdomain_unread_counts;
    let set_flash_subdomain_id = state.set_flash_subdomain_id;

    Effect::new(move |_| {
        if let Some(t) = token.get() {
            // Connect to WebSocket
            match websocket::connect_websocket(t.clone(), move |message| {
                // Handle incoming WebSocket messages using typed WsMessage
                if let Ok(ws_msg) = serde_json::from_str::<common::websocket::WsMessage>(&message) {
                    match ws_msg {
                        common::websocket::WsMessage::Connected => {
                            leptos::logging::log!("WebSocket connected");
                        }
                        common::websocket::WsMessage::SubdomainCreated { subdomain } => {
                            // Handle new subdomain creation
                            set_subdomains.update(|subs| subs.push(subdomain));
                        }
                        common::websocket::WsMessage::NewRequest {
                            subdomain_id,
                            request_id,
                            request,
                        } => {
                            // Add request to list immediately
                            set_requests.update(|reqs| reqs.insert(0, request));

                            // Trigger new request animation
                            set_new_request_id.set(Some(request_id));
                            spawn_local(async move {
                                gloo_timers::future::TimeoutFuture::new(2000).await;
                                set_new_request_id.set(None);
                            });

                            // Increment unread count if page is hidden OR viewing different subdomain
                            let current_subdomain = selected_subdomain.get_untracked();
                            let should_increment = !is_page_visible.get_untracked()
                                || (current_subdomain.is_some()
                                    && current_subdomain != Some(subdomain_id));

                            if should_increment {
                                set_subdomain_unread_counts.update(|counts| {
                                    *counts.entry(subdomain_id).or_insert(0) += 1;
                                });
                                update_page_title(&subdomain_unread_counts.get_untracked());

                                // Flash animation only if page is visible
                                if is_page_visible.get_untracked() {
                                    set_flash_subdomain_id.set(Some(subdomain_id));
                                    spawn_local(async move {
                                        gloo_timers::future::TimeoutFuture::new(500).await;
                                        set_flash_subdomain_id.set(None);
                                    });
                                }
                            }
                        }
                    }
                }
            }) {
                Ok(_) => {}
                Err(e) => {
                    leptos::logging::error!("WebSocket connection failed: {:?}", e);
                }
            }
        }
    });
}

/// Setup subdomain selection from URL query parameter
pub fn setup_subdomain_selection(
    state: &DashboardState,
    query: Memo<leptos_router::params::ParamsMap>,
) {
    let set_selected_subdomain = state.set_selected_subdomain;

    Effect::new(move |_| {
        if let Some(subdomain_id_str) = query.get().get("subdomain") {
            if let Ok(subdomain_id) = uuid::Uuid::parse_str(&subdomain_id_str) {
                set_selected_subdomain.set(Some(subdomain_id));
            }
        }
    });
}

/// Start the token refresh loop
/// This should only be called after CSRF token is fetched
fn start_token_refresh_loop() {
    spawn_local(async move {
        // Refresh token immediately on dashboard load
        match api::refresh_token().await {
            Ok(_) => {
                leptos::logging::log!("Token refreshed on dashboard load");
            }
            Err(e) => {
                leptos::logging::error!("Failed to refresh token on load: {}", e);
            }
        }

        // Fetch refresh interval from config
        let refresh_interval_minutes = match api::get_config().await {
            Ok(config) => config.jwt_refresh_interval_minutes,
            Err(e) => {
                leptos::logging::error!("Failed to fetch config for token refresh: {}", e);
                30
            }
        };

        let refresh_interval_ms = (refresh_interval_minutes as u32) * 60 * 1000;
        leptos::logging::log!(
            "Token refresh interval set to {} minutes",
            refresh_interval_minutes
        );

        loop {
            // Wait for the configured interval
            gloo_timers::future::TimeoutFuture::new(refresh_interval_ms).await;

            // Attempt to refresh the token
            match api::refresh_token().await {
                Ok(_) => {
                    leptos::logging::log!("Token refreshed successfully");
                }
                Err(e) => {
                    leptos::logging::error!("Failed to refresh token: {}", e);
                    // If refresh fails, user will be logged out on next API call
                }
            }
        }
    });
}

/// Setup error auto-clear effect - clears error messages after 5 seconds
pub fn setup_error_auto_clear(state: &DashboardState) {
    let error = state.error;
    let set_error = state.set_error;

    Effect::new(move |_| {
        if error.get().is_some() {
            spawn_local(async move {
                gloo_timers::future::TimeoutFuture::new(1500).await;
                set_error.set(None);
            });
        }
    });
}

/// Setup dark mode effect - syncs with localStorage and document class
pub fn setup_dark_mode(state: &DashboardState) {
    let dark_mode = state.dark_mode;

    // Apply initial dark mode class
    Effect::new(move |_| {
        let is_dark = dark_mode.get();

        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            if let Some(html) = document.document_element() {
                if is_dark {
                    let _ = html.class_list().add_1("dark");
                } else {
                    let _ = html.class_list().remove_1("dark");
                }
            }
        }

        // Save to localStorage
        if let Some(storage) = web_sys::window()
            .and_then(|w| w.local_storage().ok())
            .flatten()
        {
            let _ = storage.set_item("dark_mode", &is_dark.to_string());
        }
    });
}
