mod components;
mod effects;
mod state;
mod utils;

use crate::{api, config::MAX_BODY_LENGTH_BEFORE_EXPAND};
use common::{HttpRequest, Subdomain};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_navigate, use_query_map};

use components::{
    DeleteRequestsConfirmModal, DeleteSubdomainConfirmModal, ResponseConfigModal,
    ResponseConfigModalProps, SearchAndFilters,
};
use state::DashboardState;
use utils::clipboard::copy_to_clipboard;
use utils::filters::apply_filters;
use utils::formatters::format_body;
use utils::get_domain;
use utils::title::update_page_title;

#[component]
pub fn Dashboard() -> impl IntoView {
    // Initialize state
    let state = DashboardState::new();

    let navigate = use_navigate();
    let query = use_query_map();

    // Setup all effects
    effects::setup_auth_check(&state, navigate.clone());
    effects::setup_config_loading(&state);
    effects::setup_subdomain_loading(&state);
    effects::setup_request_loading(&state);
    effects::setup_visibility_tracking(&state);
    effects::setup_websocket(&state);
    effects::setup_subdomain_selection(&state, query);
    effects::setup_error_auto_clear(&state);
    effects::setup_dark_mode(&state);

    // Action handlers
    let create_subdomain_action = move |_| {
        // Prevent double-clicks by checking if already loading
        if state.loading.get() {
            return;
        }

        if state.token.get().is_some() {
            state.set_loading.set(true);
            state.set_error.set(None);

            spawn_local(async move {
                match api::create_subdomain().await {
                    Ok(subdomain) => {
                        state.set_subdomains.update(|subs| subs.push(subdomain));
                        state.set_error.set(None);
                    }
                    Err(e) => state.set_error.set(Some(e)),
                }
                state.set_loading.set(false);
            });
        }
    };

    let delete_request_action = move |request_id: uuid::Uuid| {
        if state.token.get().is_some() {
            spawn_local(async move {
                match api::delete_request(request_id).await {
                    Ok(_) => {
                        state
                            .set_requests
                            .update(|reqs| reqs.retain(|r| r.id != request_id));
                    }
                    Err(e) => state.set_error.set(Some(e)),
                }
            });
        }
    };

    let delete_subdomain_action = move |subdomain_id: uuid::Uuid, subdomain_name: String| {
        // Show custom confirmation modal
        state
            .set_subdomain_to_delete
            .set(Some((subdomain_id, subdomain_name)));
        state.set_show_delete_modal.set(true);
    };

    let delete_subdomain_all_requests_action =
        move |subdomain_id: uuid::Uuid, subdomain_name: String| {
            // Show confirmation modal
            state
                .set_subdomain_to_delete_all_requests
                .set(Some((subdomain_id, subdomain_name)));
            state.set_show_delete_all_requests_modal.set(true);
        };

    let nav2 = navigate.clone();
    let logout = move |_| {
        let nav = nav2.clone();
        spawn_local(async move {
            let _ = api::logout().await;
            nav("/", Default::default());
        });
    };

    let filtered_requests = move || {
        let reqs = state.requests.get();
        let search_query = state.search_query.get();
        let filter_method = state.filter_method.get();
        let filter_has_body = state.filter_has_body.get();
        let filter_has_query = state.filter_has_query.get();

        let mut filtered = if let Some(subdomain_id) = state.selected_subdomain.get() {
            reqs.into_iter()
                .filter(|r| r.subdomain_id == subdomain_id)
                .collect::<Vec<_>>()
        } else {
            reqs
        };

        // Apply search and filters
        filtered.retain(|r| {
            apply_filters(
                r,
                &search_query,
                &filter_method,
                &filter_has_body,
                &filter_has_query,
            )
        });

        filtered
    };

    let get_subdomain_urls = move || -> Vec<(String, String)> {
        if let Some(subdomain_id) = state.selected_subdomain.get() {
            if let Some(subdomain) = state.subdomains.get().iter().find(|s| s.id == subdomain_id) {
                let domain = get_domain();
                let protocol = if domain.starts_with("localhost") {
                    "http"
                } else {
                    "https"
                };
                let mode = state.capture_mode.get();
                let mut urls = Vec::new();

                // Add subdomain URL if mode allows it
                if mode.allows_subdomains() {
                    urls.push((
                        "Subdomain".to_string(),
                        format!("{}://{}.{}", protocol, subdomain.subdomain, domain),
                    ));
                }

                // Add path URL if mode allows it
                if mode.allows_paths() {
                    urls.push((
                        "Path".to_string(),
                        format!("{}://{}/capture/{}", protocol, domain, subdomain.subdomain),
                    ));
                }

                return urls;
            }
        }
        Vec::new()
    };

    let nav3 = navigate.clone();
    let select_subdomain = StoredValue::new(move |subdomain_id: Option<uuid::Uuid>| {
        state.set_selected_subdomain.set(subdomain_id);

        // Clear unread counts when selecting a subdomain
        if let Some(id) = subdomain_id {
            // Clear unread count for this specific subdomain
            state.set_subdomain_unread_counts.update(|counts| {
                counts.remove(&id);
            });
            update_page_title(&state.subdomain_unread_counts.get_untracked());
        }

        let options = NavigateOptions {
            replace: true,
            scroll: false,
            ..Default::default()
        };
        if let Some(id) = subdomain_id {
            nav3(&format!("/dashboard?subdomain={}", id), options);
        } else {
            nav3("/dashboard", options);
        }
    });

    view! {
        <div class="min-h-screen bg-gray-50 dark:bg-gray-900 transition-colors duration-200">
            <nav class="bg-white dark:bg-gray-800 shadow-sm transition-colors duration-200">
                <div class="max-w-[1920px] mx-auto px-4 sm:px-6 lg:px-8">
                    <div class="flex justify-between h-16">
                        <div class="flex items-center gap-3">
                            <img src="/logo.svg" alt="Requestation" class="h-10 w-10"/>
                            <h1 class="text-2xl font-bold text-purple-600 dark:text-purple-400">"Requestation"</h1>
                        </div>
                        <div class="flex items-center gap-4">
                            {move || state.user.get().map(|user| {
                                view! {
                                    <span class="text-sm text-gray-700 dark:text-gray-300">
                                        {user.username}
                                    </span>
                                }
                            })}
                            <button
                                on:click=move |_| {
                                    state.set_dark_mode.update(|dark| *dark = !*dark);
                                }
                                class="p-2 rounded-lg hover:bg-gray-100 dark:hover:bg-gray-700 transition-colors"
                                title={move || if state.dark_mode.get() { "Switch to light mode" } else { "Switch to dark mode" }}
                            >
                                {move || if state.dark_mode.get() {
                                    view! {
                                        <svg class="w-5 h-5 text-yellow-500" fill="currentColor" viewBox="0 0 20 20">
                                            <path d="M10 2a1 1 0 011 1v1a1 1 0 11-2 0V3a1 1 0 011-1zm4 8a4 4 0 11-8 0 4 4 0 018 0zm-.464 4.95l.707.707a1 1 0 001.414-1.414l-.707-.707a1 1 0 00-1.414 1.414zm2.12-10.607a1 1 0 010 1.414l-.706.707a1 1 0 11-1.414-1.414l.707-.707a1 1 0 011.414 0zM17 11a1 1 0 100-2h-1a1 1 0 100 2h1zm-7 4a1 1 0 011 1v1a1 1 0 11-2 0v-1a1 1 0 011-1zM5.05 6.464A1 1 0 106.465 5.05l-.708-.707a1 1 0 00-1.414 1.414l.707.707zm1.414 8.486l-.707.707a1 1 0 01-1.414-1.414l.707-.707a1 1 0 011.414 1.414zM4 11a1 1 0 100-2H3a1 1 0 000 2h1z"/>
                                        </svg>
                                    }
                                } else {
                                    view! {
                                        <svg class="w-5 h-5 text-gray-700 dark:text-gray-300" fill="currentColor" viewBox="0 0 20 20">
                                            <path d="M17.293 13.293A8 8 0 016.707 2.707a8.001 8.001 0 1010.586 10.586z"/>
                                        </svg>
                                    }
                                }}
                            </button>
                            <button
                                on:click=logout
                                class="px-4 py-2 text-sm text-gray-700 dark:text-gray-300 hover:text-gray-900 dark:hover:text-white transition-colors"
                            >
                                "Logout"
                            </button>
                        </div>
                    </div>
                </div>
            </nav>

            <div class="max-w-[1920px] mx-auto px-4 sm:px-6 lg:px-8 py-8">
                {move || state.error.get().map(|e| view! {
                    <div class="mb-4 rounded-md bg-red-50 dark:bg-red-900/20 p-4 flex items-start justify-between gap-3">
                        <p class="text-sm text-red-800 dark:text-red-200 flex-1">{e}</p>
                        <button
                            on:click=move |_| state.set_error.set(None)
                            class="text-red-800 dark:text-red-200 hover:text-red-900 dark:hover:text-red-100 transition-colors flex-shrink-0"
                            aria-label="Dismiss error"
                        >
                            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path>
                            </svg>
                        </button>
                    </div>
                })}

                <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
                    // Subdomains panel
                    <div class="lg:col-span-1">
                        <div class="bg-white dark:bg-gray-800 rounded-lg shadow p-6 transition-colors duration-200">
                            <h2 class="text-lg font-semibold mb-4 text-gray-900 dark:text-white">"Your Subdomains"</h2>

                            <div class="mb-4">
                                <button
                                    on:click=create_subdomain_action
                                    disabled=move || state.loading.get()
                                    class="w-full px-4 py-3 bg-blue-600 dark:bg-blue-500 text-white rounded-md hover:bg-blue-700 dark:hover:bg-blue-600 disabled:opacity-50 font-semibold flex items-center justify-center gap-2 transition-colors"
                                >
                                    <span>"🎲"</span>
                                    {move || if state.loading.get() { "Generating..." } else { "Generate New Subdomain" }}
                                </button>
                                <p class="mt-2 text-xs text-gray-500 dark:text-gray-400 text-center">
                                    "Creates a random 4-word subdomain name"
                                </p>
                            </div>

                            <div class="space-y-2">
                                <button
                                    on:click=move |_| {
                                        select_subdomain.with_value(|f| f(None));
                                        // Clear all subdomain unread counts when viewing all requests
                                        state.set_subdomain_unread_counts.update(|counts| counts.clear());
                                        update_page_title(&state.subdomain_unread_counts.get_untracked());
                                    }
                                    class=move || if state.selected_subdomain.get().is_none() {
                                        "w-full text-left px-4 py-2 bg-blue-50 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300 rounded-md transition-colors"
                                    } else {
                                        "w-full text-left px-4 py-2 hover:bg-gray-50 dark:hover:bg-gray-700 text-gray-700 dark:text-gray-300 rounded-md transition-colors"
                                    }
                                >
                                    "All Requests"
                                </button>

                                <For
                                    each=move || state.subdomains.get()
                                    key=|subdomain| subdomain.id
                                    children=move |subdomain: Subdomain| {
                                        let subdomain_id = subdomain.id;
                                        let subdomain_name = subdomain.subdomain.clone();
                                        let subdomain_name_for_delete = subdomain_name.clone();
                                        let subdomain_name_for_delete_all_requests = subdomain_name.clone();
                                        view! {
                                            <div class="flex items-center gap-2">
                                                <button
                                                    on:click=move |_| {
                                                        select_subdomain.with_value(|f| f(Some(subdomain_id)));
                                                        // Clear unread count for this subdomain
                                                        state.set_subdomain_unread_counts.update(|counts| {
                                                            counts.remove(&subdomain_id);
                                                        });
                                                        // Update page title to reflect new count
                                                        update_page_title(&state.subdomain_unread_counts.get_untracked());
                                                    }
                                                    class=move || {
                                                        let base = if state.selected_subdomain.get() == Some(subdomain_id) {
                                                            "flex-1 text-left px-4 py-2 bg-blue-50 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300 rounded-md flex items-center justify-between transition-colors"
                                                        } else {
                                                            "flex-1 text-left px-4 py-2 hover:bg-gray-50 dark:hover:bg-gray-700 text-gray-700 dark:text-gray-300 rounded-md flex items-center justify-between transition-colors"
                                                        };
                                                        // Add flash animation class
                                                        if state.flash_subdomain_id.get() == Some(subdomain_id) {
                                                            format!("{} animate-pulse bg-yellow-100 dark:bg-yellow-900/30", base)
                                                        } else {
                                                            base.to_string()
                                                        }
                                                    }
                                                >
                                                    <span>{subdomain_name}</span>
                                                    {move || {
                                                        let count = state.subdomain_unread_counts.get().get(&subdomain_id).copied().unwrap_or(0);
                                                        if count > 0 {
                                                            view! {
                                                                <span class="ml-2 px-2 py-0.5 text-xs font-semibold bg-red-500 text-white rounded-full">
                                                                    {count.to_string()}
                                                                </span>
                                                            }.into_any()
                                                        } else {
                                                            view! { <span></span> }.into_any()
                                                        }
                                                    }}
                                                    {move || {
                                                        let status_code = state.subdomains.get()
                                                            .iter()
                                                            .find(|s| s.id == subdomain_id)
                                                            .map(|s| s.response_status_code)
                                                            .unwrap_or(200);

                                                        let status_color = match status_code {
                                                            200..=299 => "bg-green-100 text-green-700",
                                                            300..=399 => "bg-blue-100 text-blue-700",
                                                            400..=499 => "bg-yellow-100 text-yellow-700",
                                                            500..=599 => "bg-red-100 text-red-700",
                                                            _ => "bg-gray-100 text-gray-700",
                                                        };

                                                        view! {
                                                            <span class=format!("ml-auto px-1.5 py-0.5 text-xs font-mono font-semibold rounded {}", status_color)>
                                                                {status_code.to_string()}
                                                            </span>
                                                        }
                                                    }}
                                                </button>
                                                <Show when=move || state.enable_subdomain_configuration.get()>
                                                    <button
                                                        on:click=move |_| {
                                                            state.set_subdomain_to_configure.set(Some(subdomain_id));
                                                            state.set_show_response_modal.set(true);
                                                        }
                                                        class="px-2 py-1 text-blue-600 dark:text-blue-400 hover:bg-blue-50 dark:hover:bg-blue-900/30 rounded-md text-xs transition-colors"
                                                        title="Configure response"
                                                    >
                                                        "⚙"
                                                    </button>
                                                </Show>
                                                <button
                                                    on:click=move |_| {
                                                        delete_subdomain_all_requests_action(subdomain_id, subdomain_name_for_delete_all_requests.clone())
                                                    }
                                                    class="px-2 py-1 text-orange-600 dark:text-orange-400 hover:bg-orange-50 dark:hover:bg-orange-900/30 rounded-md text-xs transition-colors"
                                                    title="Delete all requests for this subdomain"
                                                >
                                                    "🗑"
                                                </button>
                                                <button
                                                    on:click=move |_| delete_subdomain_action(subdomain_id, subdomain_name_for_delete.clone())
                                                    class="px-2 py-2 text-red-600 dark:text-red-400 hover:bg-red-50 dark:hover:bg-red-900/30 rounded-md transition-colors"
                                                    title="Delete subdomain"
                                                >
                                                    "×"
                                                </button>
                                            </div>
                                        }
                                    }
                                />
                            </div>
                        </div>
                    </div>

                    // Requests panel
                    <div class="lg:col-span-2">
                        <div class="bg-white dark:bg-gray-800 rounded-lg shadow p-6 transition-colors duration-200">
                            <h2 class="text-lg font-semibold mb-4 text-gray-900 dark:text-white">"Requests"</h2>

                            {move || {
                                let urls = get_subdomain_urls();
                                if urls.is_empty() {
                                    None
                                } else {
                                    let url_count = urls.len();
                                    let is_multiple = url_count > 1;
                                    Some(view! {
                                        <div class="mb-4 p-4 bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-lg transition-colors">
                                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                                {if is_multiple { "Capture URLs" } else { "Capture URL" }}
                                            </label>
                                            <For
                                                each=move || urls.clone()
                                                key=|(label, _)| label.clone()
                                                children=move |(label, url)| {
                                                    view! {
                                                        <div class="mb-3 last:mb-0">
                                                            {if is_multiple {
                                                                Some(view! {
                                                                    <div class="text-xs font-semibold text-gray-600 dark:text-gray-400 mb-1">{label}</div>
                                                                })
                                                            } else {
                                                                None
                                                            }}
                                                            <div class="flex gap-2">
                                                                <input
                                                                    type="text"
                                                                    readonly
                                                                    value=url.clone()
                                                                    class="flex-1 px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 font-mono text-sm transition-colors"
                                                                />
                                                                {{
                                                                let url_for_copy = url.clone();
                                                                let url_for_class = url.clone();
                                                                let url_for_text = url.clone();
                                                                view! {
                                                                    <button
                                                                        on:click=move |_| {
                                                                            copy_to_clipboard(url_for_copy.clone());

                                                                            // Show visual feedback
                                                                            state.set_copied_url.set(Some(url_for_copy.clone()));

                                                                            // Clear feedback after 0.75 seconds
                                                                            set_timeout(
                                                                                move || {
                                                                                    state.set_copied_url.set(None);
                                                                                },
                                                                                std::time::Duration::from_secs_f64(0.75),
                                                                            );
                                                                        }
                                                                        class=move || {
                                                                            if state.copied_url.get().as_ref() == Some(&url_for_class) {
                                                                                "px-4 py-2 bg-green-600 dark:bg-green-500 text-white rounded-md font-semibold flex items-center gap-2 transition-all duration-500"
                                                                            } else {
                                                                                "px-4 py-2 bg-blue-600 dark:bg-blue-500 text-white rounded-md hover:bg-blue-700 dark:hover:bg-blue-600 font-semibold flex items-center gap-2 transition-all duration-500"
                                                                            }
                                                                        }
                                                                        title="Copy to clipboard"
                                                                    >
                                                                        <span>"📋"</span>
                                                                        {move || {
                                                                            if state.copied_url.get().as_ref() == Some(&url_for_text) {
                                                                                "Copied!"
                                                                            } else {
                                                                                "Copy"
                                                                            }
                                                                        }}
                                                                    </button>
                                                                }
                                                                }}
                                                            </div>
                                                        </div>
                                                    }
                                                }
                                            />
                                            <p class="mt-2 text-xs text-gray-600">
                                                "Send HTTP requests to " {if is_multiple { "these URLs" } else { "this URL" }} " to see them appear below"
                                            </p>
                                        </div>
                                    })
                                }
                            }}

                            // Search and Filters
                            {
                                let all_requests = state.requests.get();
                                let subdomain_requests = if let Some(subdomain_id) = state.selected_subdomain.get() {
                                    all_requests.into_iter()
                                        .filter(|r| r.subdomain_id == subdomain_id)
                                        .collect::<Vec<_>>()
                                } else {
                                    all_requests
                                };
                                let total_count = subdomain_requests.len();
                                let filtered_count = filtered_requests().len();

                                view! {
                                    <SearchAndFilters
                                        search_query=state.search_query
                                        set_search_query=state.set_search_query
                                        filter_method=state.filter_method
                                        set_filter_method=state.set_filter_method
                                        filter_has_body=state.filter_has_body
                                        set_filter_has_body=state.set_filter_has_body
                                        filter_has_query=state.filter_has_query
                                        set_filter_has_query=state.set_filter_has_query
                                        show_filters=state.show_filters
                                        set_show_filters=state.set_show_filters
                                        filtered_count=filtered_count
                                        total_count=total_count
                                    />
                                }
                            }

                            <div class="space-y-4">
                                <For
                                    each=filtered_requests
                                    key=|request| request.id
                                    children=move |request: HttpRequest| {
                                        let request_id = request.id;
                                        let request_headers = request.headers.clone();
                                        let nav4 = navigate.clone();
                                        let method_color = match request.method.as_str() {
                                            "GET" => "bg-green-100 text-green-800",
                                            "POST" => "bg-blue-100 text-blue-800",
                                            "PUT" => "bg-yellow-100 text-yellow-800",
                                            "DELETE" => "bg-red-100 text-red-800",
                                            _ => "bg-gray-100 text-gray-800",
                                        };

                                        // Check if this is a new request for animation
                                        let is_new = state.new_request_id.get() == Some(request_id);
                                        let animation_class = if is_new {
                                            "flash-animation"
                                        } else {
                                            ""
                                        };

                                        view! {
                                            <div class=format!("border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-700 rounded-lg p-4 transition-colors {}", animation_class)>
                                                <div class="flex items-start justify-between mb-2">
                                                    <div class="flex items-center gap-2">
                                                        <span class=format!("px-2 py-1 text-xs font-semibold rounded {}", method_color)>
                                                            {request.method.clone()}
                                                        </span>
                                                        <span class="font-mono text-sm text-gray-900 dark:text-gray-100">{request.path.clone()}</span>
                                                    </div>
                                                    <div class="flex items-center gap-2">
                                                        <button
                                                            on:click={
                                                                let request_for_curl = request.clone();
                                                                let subdomain_name = state.subdomains.get()
                                                                    .iter()
                                                                    .find(|s| s.id == request.subdomain_id)
                                                                    .map(|s| s.subdomain.clone())
                                                                    .unwrap_or_else(|| "unknown".to_string());
                                                                let hostname = state.hostname.get();
                                                                let set_copied_curl_id = state.set_copied_curl_id;
                                                                move |_| {
                                                                    // Parse hostname to extract scheme and domain
                                                                    let (scheme, domain) = if hostname.starts_with("http://") {
                                                                        ("http", hostname.trim_start_matches("http://"))
                                                                    } else if hostname.starts_with("https://") {
                                                                        ("https", hostname.trim_start_matches("https://"))
                                                                    } else {
                                                                        ("http", hostname.as_str())
                                                                    };

                                                                    let base_url = format!("{}://{}.{}", scheme, subdomain_name, domain);
                                                                    let curl_command = utils::curl::generate_curl_command(&request_for_curl, &base_url);
                                                                    utils::clipboard::copy_to_clipboard(curl_command);

                                                                    // Show visual feedback
                                                                    set_copied_curl_id.set(Some(request_id));

                                                                    // Clear feedback after 2 seconds
                                                                    leptos::task::spawn_local(async move {
                                                                        gloo_timers::future::TimeoutFuture::new(750).await;
                                                                        set_copied_curl_id.set(None);
                                                                    });
                                                                }
                                                            }
                                                            class="text-blue-600 dark:text-blue-400 hover:text-blue-800 dark:hover:text-blue-300 text-sm transition-colors"
                                                            title="Copy as cURL"
                                                        >
                                                            {move || {
                                                                if state.copied_curl_id.get() == Some(request_id) {
                                                                    "✓ Copied!"
                                                                } else {
                                                                    "📋 cURL"
                                                                }
                                                            }}
                                                        </button>
                                                        <button
                                                            on:click=move |_| delete_request_action(request_id)
                                                            class="text-red-600 dark:text-red-400 hover:text-red-800 dark:hover:text-red-300 transition-colors"
                                                        >
                                                            "Delete"
                                                        </button>
                                                    </div>
                                                </div>
                                                <div class="text-xs text-gray-500 dark:text-gray-400 mb-2">
                                                    // Show subdomain name (clickable to filter)
                                                    {move || {
                                                        let subdomain_id = request.subdomain_id;
                                                        let subdomain_name = state.subdomains.get()
                                                            .iter()
                                                            .find(|s| s.id == subdomain_id)
                                                            .map(|s| s.subdomain.clone())
                                                            .unwrap_or_else(|| "unknown".to_string());
                                                        let nav = nav4.clone();
                                                        view! {
                                                            <button
                                                                on:click=move |_| {
                                                                    state.set_selected_subdomain.set(Some(subdomain_id));
                                                                    nav(&format!("?subdomain={}", subdomain_id), Default::default());
                                                                }
                                                                class="font-mono text-purple-600 dark:text-purple-400 hover:text-purple-800 dark:hover:text-purple-300 hover:underline cursor-pointer transition-colors"
                                                            >
                                                                {subdomain_name}
                                                            </button>
                                                            <span class="text-gray-400 dark:text-gray-500">" • "</span>
                                                        }
                                                    }}
                                                    <span>{request.created_at.format("%Y-%m-%d %H:%M:%S").to_string()}</span>
                                                </div>
                                                {request.query.as_ref().map(|q| view! {
                                                    <div class="text-sm text-gray-600 dark:text-gray-400 mb-2">
                                                        <span class="font-semibold">"Query: "</span>
                                                        {q.clone()}
                                                    </div>
                                                })}

                                                // Headers section (expandable)
                                                <div class="mt-2">
                                                    <button
                                                        on:click=move |_| {
                                                            state.set_expanded_headers.update(|set| {
                                                                if set.contains(&request_id) {
                                                                    set.remove(&request_id);
                                                                } else {
                                                                    set.insert(request_id);
                                                                }
                                                            });
                                                        }
                                                        class="text-sm font-semibold text-gray-700 dark:text-gray-300 hover:text-blue-600 dark:hover:text-blue-400 flex items-center gap-1 transition-colors"
                                                    >
                                                        {move || if state.expanded_headers.get().contains(&request_id) {
                                                            "▼ Headers"
                                                        } else {
                                                            "▶ Headers"
                                                        }}
                                                    </button>
                                                    {{
                                                    let headers_for_display = request_headers.clone();
                                                    move || {
                                                        if state.expanded_headers.get().contains(&request_id) {
                                                            let headers = headers_for_display.clone();
                                                            if headers.is_empty() {
                                                                view! {
                                                                    <div class="mt-2 p-2 bg-gray-50 dark:bg-gray-700 rounded transition-colors">
                                                                        <div class="text-xs text-gray-500 dark:text-gray-400">"No headers"</div>
                                                                    </div>
                                                                }.into_any()
                                                            } else {
                                                                let headers_vec: Vec<(String, String)> = headers.into_iter().collect();
                                                                view! {
                                                                    <div class="mt-2 p-2 bg-gray-50 dark:bg-gray-700 rounded transition-colors">
                                                                        <div class="space-y-1">
                                                                            {headers_vec.into_iter().map(|(key, value)| {
                                                                                view! {
                                                                                    <div class="text-xs">
                                                                                        <span class="font-semibold text-gray-700 dark:text-gray-300">{key}": "</span>
                                                                                        <span class="text-gray-600 dark:text-gray-400">{value}</span>
                                                                                    </div>
                                                                                }
                                                                            }).collect_view()}
                                                                        </div>
                                                                    </div>
                                                                }.into_any()
                                                            }
                                                        } else {
                                                            view! { <div></div> }.into_any()
                                                        }
                                                    }
                                                    }}
                                                </div>

                                                {request.body.as_ref().map(|b| {
                                                    let body_raw = b.clone();
                                                    let (formatted, format_type) = format_body(b, &request_headers);
                                                    let can_prettify = format_type == "json" || format_type == "xml";
                                                    let format_label = match format_type {
                                                        "json" => "JSON",
                                                        "xml" => "XML",
                                                        "json_invalid" => "JSON (invalid)",
                                                        "xml_invalid" => "XML (invalid)",
                                                        _ => "Text",
                                                    };

                                                    // Truncate large bodies
                                                    let is_large = body_raw.len() > MAX_BODY_LENGTH_BEFORE_EXPAND || formatted.len() > MAX_BODY_LENGTH_BEFORE_EXPAND;

                                                    view! {
                                                        <div class="mt-2">
                                                            <div class="flex items-center gap-2 mb-1">
                                                                <span class="text-sm font-semibold text-gray-700 dark:text-gray-300">"Body:"</span>
                                                                <span class="text-xs px-2 py-0.5 bg-blue-50 text-blue-600 border border-blue-200 rounded-sm font-medium">
                                                                    {format_label}
                                                                </span>
                                                                {can_prettify.then(|| {
                                                                    view! {
                                                                        <button
                                                                            on:click=move |_| {
                                                                                state.set_prettified_bodies.update(|set| {
                                                                                    if set.contains(&request_id) {
                                                                                        set.remove(&request_id);
                                                                                    } else {
                                                                                        set.insert(request_id);
                                                                                    }
                                                                                });
                                                                            }
                                                                            class="text-xs px-2 py-0.5 bg-purple-100 text-purple-700 rounded hover:bg-purple-200 transition"
                                                                        >
                                                                            {move || if state.prettified_bodies.get().contains(&request_id) {
                                                                                "Raw"
                                                                            } else {
                                                                                "Prettify"
                                                                            }}
                                                                        </button>
                                                                    }
                                                                })}
                                                                {is_large.then(|| {
                                                                    view! {
                                                                        <button
                                                                            on:click=move |_| {
                                                                                state.set_expanded_bodies.update(|set| {
                                                                                    if set.contains(&request_id) {
                                                                                        set.remove(&request_id);
                                                                                    } else {
                                                                                        set.insert(request_id);
                                                                                    }
                                                                                });
                                                                            }
                                                                            class="text-xs px-2 py-0.5 bg-green-100 text-green-700 rounded hover:bg-green-200 transition"
                                                                        >
                                                                            {move || if state.expanded_bodies.get().contains(&request_id) {
                                                                                "Collapse"
                                                                            } else {
                                                                                "Expand"
                                                                            }}
                                                                        </button>
                                                                    }
                                                                })}
                                                                {{
                                                                let formatted_for_copy = formatted.clone();
                                                                let body_raw_for_copy = body_raw.clone();
                                                                view! {
                                                                    <button
                                                                        on:click=move |_| {
                                                                            let is_prettified = state.prettified_bodies.get().contains(&request_id);
                                                                            let content = if is_prettified {
                                                                                formatted_for_copy.clone()
                                                                            } else {
                                                                                body_raw_for_copy.clone()
                                                                            };
                                                                            copy_to_clipboard(content);

                                                                            state.set_copied_body_id.set(Some(request_id));
                                                                            set_timeout(
                                                                                move || {
                                                                                    state.set_copied_body_id.set(None);
                                                                                },
                                                                                std::time::Duration::from_secs_f64(0.75),
                                                                            );
                                                                        }
                                                                        class=move || {
                                                                            if state.copied_body_id.get() == Some(request_id) {
                                                                                "text-xs px-2 py-0.5 bg-green-100 text-green-700 rounded transition-all duration-500"
                                                                            } else {
                                                                                "text-xs px-2 py-0.5 bg-gray-100 text-gray-700 rounded hover:bg-gray-200 transition-all duration-500"
                                                                            }
                                                                        }
                                                                        title="Copy body to clipboard"
                                                                    >
                                                                        {move || {
                                                                            if state.copied_body_id.get() == Some(request_id) {
                                                                                "Copied!"
                                                                            } else {
                                                                                "Copy"
                                                                            }
                                                                        }}
                                                                    </button>
                                                                }
                                                                }}
                                                            </div>
                                                            <pre class="mt-1 p-3 bg-gray-900 text-gray-100 rounded text-xs overflow-x-auto font-mono">
                                                                {move || {
                                                                    let is_prettified = state.prettified_bodies.get().contains(&request_id);
                                                                    let is_expanded = state.expanded_bodies.get().contains(&request_id);
                                                                    let content = if is_prettified {
                                                                        formatted.clone()
                                                                    } else {
                                                                        body_raw.clone()
                                                                    };

                                                                    // Truncate if not expanded and content is large
                                                                    if !is_expanded && content.len() > MAX_BODY_LENGTH_BEFORE_EXPAND {
                                                                        format!("{}\n\n... (click Expand to see full body)", &content[..MAX_BODY_LENGTH_BEFORE_EXPAND])
                                                                    } else {
                                                                        content
                                                                    }
                                                                }}
                                                            </pre>
                                                        </div>
                                                    }
                                                })}
                                            </div>
                                        }
                                    }
                                />
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>

        // Confirmation Modal
        <DeleteSubdomainConfirmModal
            show=state.show_delete_modal
            subdomain_to_delete=state.subdomain_to_delete
            on_confirm=move || {
                if let Some((subdomain_id, _)) = state.subdomain_to_delete.get() {
                    if state.token.get().is_some() {
                        spawn_local(async move {
                            match api::delete_subdomain(subdomain_id).await {
                                Ok(_) => {
                                    state.set_subdomains.update(|subs| subs.retain(|s| s.id != subdomain_id));
                                    state.set_requests.update(|reqs| reqs.retain(|r| r.subdomain_id != subdomain_id));
                                }
                                Err(e) => state.set_error.set(Some(e)),
                            }
                        });
                    }
                }
                state.set_show_delete_modal.set(false);
                state.set_subdomain_to_delete.set(None);
            }
            on_cancel=move || {
                state.set_show_delete_modal.set(false);
                state.set_subdomain_to_delete.set(None);
            }
        />

        // Delete Requests Confirmation Modal
        <DeleteRequestsConfirmModal
            show=state.show_delete_all_requests_modal
            subdomain_to_delete_all_requests=state.subdomain_to_delete_all_requests
            on_confirm=move || {
                if let Some((subdomain_id, _)) = state.subdomain_to_delete_all_requests.get() {
                    if state.token.get().is_some() {
                        spawn_local(async move {
                            match api::delete_subdomain_all_requests(subdomain_id).await {
                                Ok(_) => {
                                    // Remove all requests for this subdomain from state
                                    state.set_requests.update(|reqs| {
                                        reqs.retain(|r| r.subdomain_id != subdomain_id);
                                    });
                                }
                                Err(e) => state.set_error.set(Some(e)),
                            }
                        });
                    }
                }
                state.set_show_delete_all_requests_modal.set(false);
                state.set_subdomain_to_delete_all_requests.set(None);
            }
            on_cancel=move || {
                state.set_show_delete_all_requests_modal.set(false);
                state.set_subdomain_to_delete_all_requests.set(None);
            }
        />

        // Response Configuration Modal
        {
            let subdomain_memo: Memo<Option<common::Subdomain>> = Memo::new(move |_| {
                state.subdomain_to_configure.get().and_then(|id| {
                    state.subdomains.get().into_iter().find(|s| s.id == id)
                })
            });

            ResponseConfigModal(
                ResponseConfigModalProps {
                    show: state.show_response_modal,
                    subdomain: subdomain_memo,
                    on_save: move |status_code, headers, body| {
                        if let Some(subdomain_id) = state.subdomain_to_configure.get() {
                            spawn_local(async move {
                                let payload = common::UpdateSubdomainResponseRequest {
                                    response_status_code: status_code,
                                    response_headers: headers,
                                    response_body: body,
                                };

                                match api::update_subdomain_response(subdomain_id, payload).await {
                                    Ok(updated_subdomain) => {
                                        // Update the subdomain in the list
                                        state.set_subdomains.update(|subs| {
                                            if let Some(sub) = subs.iter_mut().find(|s| s.id == subdomain_id) {
                                                *sub = updated_subdomain;
                                            }
                                        });
                                        state.set_show_response_modal.set(false);
                                        state.set_subdomain_to_configure.set(None);
                                    }
                                    Err(e) => {
                                        state.set_error.set(Some(format!("Failed to update response: {}", e)));
                                    }
                                }
                            });
                        }
                    },
                    on_cancel: move || {
                        state.set_show_response_modal.set(false);
                        state.set_subdomain_to_configure.set(None);
                    },
                }
            )
        }
    }
}
