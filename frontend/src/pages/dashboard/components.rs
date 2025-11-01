use leptos::prelude::*;
use std::collections::HashMap;

/// Search and filters component
#[component]
pub fn SearchAndFilters(
    search_query: ReadSignal<String>,
    set_search_query: WriteSignal<String>,
    filter_method: ReadSignal<Option<String>>,
    set_filter_method: WriteSignal<Option<String>>,
    filter_has_body: ReadSignal<Option<bool>>,
    set_filter_has_body: WriteSignal<Option<bool>>,
    filter_has_query: ReadSignal<Option<bool>>,
    set_filter_has_query: WriteSignal<Option<bool>>,
    show_filters: ReadSignal<bool>,
    set_show_filters: WriteSignal<bool>,
    filtered_count: usize,
    total_count: usize,
) -> impl IntoView {
    let has_active_filters = move || {
        !search_query.get().is_empty()
            || filter_method.get().is_some()
            || filter_has_body.get().is_some()
            || filter_has_query.get().is_some()
    };

    let clear_all_filters = move |_| {
        set_search_query.set(String::new());
        set_filter_method.set(None);
        set_filter_has_body.set(None);
        set_filter_has_query.set(None);
    };

    view! {
        <div class="mb-4 space-y-3">
            // Search Bar
            <div class="flex gap-2">
                <div class="relative flex-1">
                    <input
                        type="text"
                        placeholder="Search requests (method, path, headers, body...)"
                        class="w-full px-4 py-2 pl-10 border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 placeholder-gray-500 dark:placeholder-gray-400 rounded-lg focus:ring-2 focus:ring-blue-500 dark:focus:ring-blue-400 focus:border-transparent transition-colors"
                        prop:value=move || search_query.get()
                        on:input=move |ev| {
                            set_search_query.set(event_target_value(&ev));
                        }
                    />
                    <svg
                        class="absolute left-3 top-2.5 h-5 w-5 text-gray-400 dark:text-gray-500"
                        fill="none"
                        stroke="currentColor"
                        viewBox="0 0 24 24"
                    >
                        <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            stroke-width="2"
                            d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                        />
                    </svg>
                </div>

                <button
                    class="px-4 py-2 bg-gray-100 dark:bg-gray-700 hover:bg-gray-200 dark:hover:bg-gray-600 text-gray-700 dark:text-gray-300 rounded-lg flex items-center gap-2 transition-colors"
                    on:click=move |_| set_show_filters.update(|v| *v = !*v)
                >
                    <svg
                        class="h-5 w-5"
                        fill="none"
                        stroke="currentColor"
                        viewBox="0 0 24 24"
                    >
                        <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            stroke-width="2"
                            d="M3 4a1 1 0 011-1h16a1 1 0 011 1v2.586a1 1 0 01-.293.707l-6.414 6.414a1 1 0 00-.293.707V17l-4 4v-6.586a1 1 0 00-.293-.707L3.293 7.293A1 1 0 013 6.586V4z"
                        />
                    </svg>
                    "Filters"
                    {move || {
                        if has_active_filters() {
                            view! {
                                <span class="ml-1 px-2 py-0.5 bg-blue-500 dark:bg-blue-400 text-white text-xs rounded-full">
                                    "●"
                                </span>
                            }
                                .into_any()
                        } else {
                            view! { <span></span> }.into_any()
                        }
                    }}

                </button>

                {move || {
                    if has_active_filters() {
                        view! {
                            <button
                                class="px-4 py-2 bg-red-100 dark:bg-red-900/30 hover:bg-red-200 dark:hover:bg-red-900/50 text-red-700 dark:text-red-300 rounded-lg transition-colors"
                                on:click=clear_all_filters
                            >
                                "Clear All"
                            </button>
                        }
                            .into_any()
                    } else {
                        view! { <span></span> }.into_any()
                    }
                }}

            </div>

            // Filter Panel
            {move || {
                if show_filters.get() {
                    view! {
                        <div class="bg-gray-50 dark:bg-gray-700 border border-gray-200 dark:border-gray-600 rounded-lg p-4 transition-colors">
                            <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                                // Method Filter
                                <div>
                                    <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                        "HTTP Method"
                                    </label>
                                    <select
                                        class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 rounded-lg focus:ring-2 focus:ring-blue-500 dark:focus:ring-blue-400 focus:border-transparent transition-colors"
                                        on:change=move |ev| {
                                            let value = event_target_value(&ev);
                                            if value.is_empty() {
                                                set_filter_method.set(None);
                                            } else {
                                                set_filter_method.set(Some(value));
                                            }
                                        }
                                    >

                                        <option value="" selected=move || filter_method.get().is_none()>
                                            "All Methods"
                                        </option>
                                        <option
                                            value="GET"
                                            selected=move || {
                                                filter_method.get() == Some("GET".to_string())
                                            }
                                        >

                                            "GET"
                                        </option>
                                        <option
                                            value="POST"
                                            selected=move || {
                                                filter_method.get() == Some("POST".to_string())
                                            }
                                        >

                                            "POST"
                                        </option>
                                        <option
                                            value="PUT"
                                            selected=move || {
                                                filter_method.get() == Some("PUT".to_string())
                                            }
                                        >

                                            "PUT"
                                        </option>
                                        <option
                                            value="PATCH"
                                            selected=move || {
                                                filter_method.get() == Some("PATCH".to_string())
                                            }
                                        >

                                            "PATCH"
                                        </option>
                                        <option
                                            value="DELETE"
                                            selected=move || {
                                                filter_method.get() == Some("DELETE".to_string())
                                            }
                                        >

                                            "DELETE"
                                        </option>
                                        <option
                                            value="HEAD"
                                            selected=move || {
                                                filter_method.get() == Some("HEAD".to_string())
                                            }
                                        >

                                            "HEAD"
                                        </option>
                                        <option
                                            value="OPTIONS"
                                            selected=move || {
                                                filter_method.get() == Some("OPTIONS".to_string())
                                            }
                                        >

                                            "OPTIONS"
                                        </option>
                                    </select>
                                </div>

                                // Has Body Filter
                                <div>
                                    <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                        "Request Body"
                                    </label>
                                    <select
                                        class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 rounded-lg focus:ring-2 focus:ring-blue-500 dark:focus:ring-blue-400 focus:border-transparent transition-colors"
                                        on:change=move |ev| {
                                            let value = event_target_value(&ev);
                                            match value.as_str() {
                                                "" => set_filter_has_body.set(None),
                                                "true" => set_filter_has_body.set(Some(true)),
                                                "false" => set_filter_has_body.set(Some(false)),
                                                _ => {}
                                            }
                                        }
                                    >

                                        <option value="" selected=move || filter_has_body.get().is_none()>
                                            "Any"
                                        </option>
                                        <option
                                            value="true"
                                            selected=move || filter_has_body.get() == Some(true)
                                        >
                                            "Has Body"
                                        </option>
                                        <option
                                            value="false"
                                            selected=move || filter_has_body.get() == Some(false)
                                        >
                                            "No Body"
                                        </option>
                                    </select>
                                </div>

                                // Has Query Filter
                                <div>
                                    <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                        "Query Parameters"
                                    </label>
                                    <select
                                        class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 rounded-lg focus:ring-2 focus:ring-blue-500 dark:focus:ring-blue-400 focus:border-transparent transition-colors"
                                        on:change=move |ev| {
                                            let value = event_target_value(&ev);
                                            match value.as_str() {
                                                "" => set_filter_has_query.set(None),
                                                "true" => set_filter_has_query.set(Some(true)),
                                                "false" => set_filter_has_query.set(Some(false)),
                                                _ => {}
                                            }
                                        }
                                    >

                                        <option
                                            value=""
                                            selected=move || filter_has_query.get().is_none()
                                        >
                                            "Any"
                                        </option>
                                        <option
                                            value="true"
                                            selected=move || filter_has_query.get() == Some(true)
                                        >
                                            "Has Query Params"
                                        </option>
                                        <option
                                            value="false"
                                            selected=move || filter_has_query.get() == Some(false)
                                        >
                                            "No Query Params"
                                        </option>
                                    </select>
                                </div>
                            </div>
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <span></span> }.into_any()
                }
            }}

            // Results Count
            {move || {
                if has_active_filters() {
                    view! {
                        <div class="text-sm text-gray-600 dark:text-gray-400">
                            "Showing "
                            <span class="font-semibold">{filtered_count}</span>
                            " of "
                            <span class="font-semibold">{total_count}</span>
                            " requests"
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <span></span> }.into_any()
                }
            }}

        </div>
    }
}

/// Delete confirmation modal component
#[component]
pub fn DeleteSubdomainConfirmModal(
    show: ReadSignal<bool>,
    subdomain_to_delete: ReadSignal<Option<(uuid::Uuid, String)>>,
    on_confirm: impl Fn() + 'static + Copy + Send,
    on_cancel: impl Fn() + 'static + Copy + Send,
) -> impl IntoView {
    use leptos::html::Div;
    let modal_ref = NodeRef::<Div>::new();

    // Auto-focus modal when it appears
    Effect::new(move |_| {
        if show.get() {
            if let Some(element) = modal_ref.get() {
                let _ = element.focus();
            }
        }
    });

    view! {
        {move || show.get().then(|| {
            let subdomain_name = subdomain_to_delete.get()
                .map(|(_, name)| name)
                .unwrap_or_else(|| String::from("this subdomain"));

            view! {
                <div
                    node_ref=modal_ref
                    class="fixed inset-0 bg-black bg-opacity-50 dark:bg-opacity-70 flex items-center justify-center z-50"
                    on:keydown=move |ev| {
                        if ev.key() == "Escape" {
                            on_cancel();
                        }
                    }
                    tabindex="-1"
                >
                    <div class="bg-white dark:bg-gray-800 rounded-lg shadow-xl max-w-md w-full mx-4 p-6 transition-colors">
                        <div class="flex items-start mb-4">
                            <div class="flex-shrink-0">
                                <svg class="h-6 w-6 text-red-600 dark:text-red-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
                                </svg>
                            </div>
                            <div class="ml-3 flex-1">
                                <h3 class="text-lg font-medium text-gray-900 dark:text-white">"Delete Subdomain"</h3>
                                <div class="mt-2 text-sm text-gray-500 dark:text-gray-400">
                                    <p>"Are you sure you want to delete subdomain "<span class="font-semibold text-gray-900 dark:text-white">{subdomain_name}</span>"?"</p>
                                    <p class="mt-2">"This will also delete all associated requests. This action cannot be undone."</p>
                                </div>
                            </div>
                        </div>
                        <div class="flex gap-3 justify-end">
                            <button
                                on:click=move |_| on_cancel()
                                class="px-4 py-2 bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 rounded-md hover:bg-gray-200 dark:hover:bg-gray-600 transition-colors"
                            >
                                "Cancel"
                            </button>
                            <button
                                on:click=move |_| on_confirm()
                                class="px-4 py-2 bg-red-600 dark:bg-red-500 text-white rounded-md hover:bg-red-700 dark:hover:bg-red-600 transition-colors"
                            >
                                "Delete"
                            </button>
                        </div>
                    </div>
                </div>
            }
        })}
    }
}

/// Delete requests confirmation modal component
#[component]
pub fn DeleteRequestsConfirmModal(
    show: ReadSignal<bool>,
    subdomain_to_delete_all_requests: ReadSignal<Option<(uuid::Uuid, String)>>,
    on_confirm: impl Fn() + 'static + Copy + Send,
    on_cancel: impl Fn() + 'static + Copy + Send,
) -> impl IntoView {
    use leptos::html::Div;
    let modal_ref = NodeRef::<Div>::new();

    // Auto-focus modal when it appears
    Effect::new(move |_| {
        if show.get() {
            if let Some(element) = modal_ref.get() {
                let _ = element.focus();
            }
        }
    });

    view! {
        {move || show.get().then(|| {
            let subdomain_name = subdomain_to_delete_all_requests.get()
                .map(|(_, name)| name)
                .unwrap_or_else(|| String::from("this subdomain"));

            view! {
                <div
                    node_ref=modal_ref
                    class="fixed inset-0 bg-black bg-opacity-50 dark:bg-opacity-70 flex items-center justify-center z-50"
                    on:keydown=move |ev| {
                        if ev.key() == "Escape" {
                            on_cancel();
                        }
                    }
                    tabindex="-1"
                >
                    <div class="bg-white dark:bg-gray-800 rounded-lg shadow-xl max-w-md w-full mx-4 p-6 transition-colors">
                        <div class="flex items-start mb-4">
                            <div class="flex-shrink-0">
                                <svg class="h-6 w-6 text-orange-600 dark:text-orange-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                                </svg>
                            </div>
                            <div class="ml-3 flex-1">
                                <h3 class="text-lg font-medium text-gray-900 dark:text-white">"Delete All Requests"</h3>
                                <div class="mt-2 text-sm text-gray-500 dark:text-gray-400">
                                    <p>"Are you sure you want to delete all requests for subdomain "<span class="font-semibold text-gray-900 dark:text-white">{subdomain_name}</span>"?"</p>
                                    <p class="mt-2">"This will delete all captured HTTP requests for this subdomain. The subdomain itself will remain active. This action cannot be undone."</p>
                                </div>
                            </div>
                        </div>
                        <div class="flex gap-3 justify-end">
                            <button
                                on:click=move |_| on_cancel()
                                class="px-4 py-2 bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 rounded-md hover:bg-gray-200 dark:hover:bg-gray-600 transition-colors"
                            >
                                "Cancel"
                            </button>
                            <button
                                on:click=move |_| on_confirm()
                                class="px-4 py-2 bg-orange-600 dark:bg-orange-500 text-white rounded-md hover:bg-orange-700 dark:hover:bg-orange-600 transition-colors"
                            >
                                "Delete Requests"
                            </button>
                        </div>
                    </div>
                </div>
            }
        })}
    }
}

/// Response configuration modal component
#[component]
pub fn ResponseConfigModal<S>(
    show: ReadSignal<bool>,
    #[prop(into)] subdomain: S,
    on_save: impl Fn(i32, HashMap<String, String>, Option<String>) + 'static + Copy + Send,
    on_cancel: impl Fn() + 'static + Copy + Send,
) -> impl IntoView
where
    S: Get<Value = Option<common::Subdomain>> + Copy + 'static,
{
    use leptos::html::Div;
    let modal_ref = NodeRef::<Div>::new();

    let (status_code, set_status_code) = signal(200);
    let (headers_text, set_headers_text) = signal(String::new());
    let (body_text, set_body_text) = signal(String::new());
    let (error_msg, set_error_msg) = signal(None::<String>);

    // Initialize form when subdomain changes
    Effect::new(move |_| {
        if let Some(sub) = subdomain.get() {
            set_status_code.set(sub.response_status_code);

            // Convert headers HashMap to text format
            let headers_str = sub
                .response_headers
                .iter()
                .map(|(k, v)| format!("{}: {}", k, v))
                .collect::<Vec<_>>()
                .join("\n");
            set_headers_text.set(headers_str);

            set_body_text.set(sub.response_body.unwrap_or_default());
            set_error_msg.set(None);
        }
    });

    let handle_save = move |_| {
        // Parse headers from text
        let headers_map: HashMap<String, String> = headers_text
            .get()
            .lines()
            .filter(|line| !line.trim().is_empty())
            .filter_map(|line| {
                let parts: Vec<&str> = line.splitn(2, ':').collect();
                if parts.len() == 2 {
                    Some((parts[0].trim().to_string(), parts[1].trim().to_string()))
                } else {
                    None
                }
            })
            .collect();

        let status = status_code.get();
        if !(100..=599).contains(&status) {
            set_error_msg.set(Some("Status code must be between 100 and 599".to_string()));
            return;
        }

        let body = body_text.get();
        let body_opt = if body.is_empty() { None } else { Some(body) };

        on_save(status, headers_map, body_opt);
    };

    // Auto-focus modal when it appears
    Effect::new(move |_| {
        if show.get() {
            if let Some(element) = modal_ref.get() {
                let _ = element.focus();
            }
        }
    });

    view! {
        {move || show.get().then(|| {
            view! {
                <div
                    node_ref=modal_ref
                    class="fixed inset-0 bg-black bg-opacity-50 dark:bg-opacity-70 flex items-center justify-center z-50 overflow-y-auto"
                    on:keydown=move |ev| {
                        if ev.key() == "Escape" {
                            on_cancel();
                        }
                    }
                    tabindex="-1"
                >
                    <div class="bg-white dark:bg-gray-800 rounded-lg shadow-xl max-w-2xl w-full mx-4 my-8 p-6 transition-colors">
                        <div class="flex items-center justify-between mb-4">
                            <h3 class="text-lg font-medium text-gray-900 dark:text-white">"Configure Response"</h3>
                            <button
                                on:click=move |_| on_cancel()
                                class="text-gray-400 dark:text-gray-500 hover:text-gray-600 dark:hover:text-gray-300 transition-colors"
                            >
                                <svg class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
                                </svg>
                            </button>
                        </div>

                        {move || error_msg.get().map(|msg| view! {
                            <div class="mb-4 p-3 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-md text-red-700 dark:text-red-200 text-sm transition-colors">
                                {msg}
                            </div>
                        })}

                        <div class="space-y-4">
                            // Status Code
                            <div>
                                <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                                    "HTTP Status Code"
                                </label>
                                <input
                                    type="number"
                                    min="100"
                                    max="599"
                                    prop:value=move || status_code.get().to_string()
                                    on:input=move |ev| {
                                        if let Ok(val) = event_target_value(&ev).parse::<i32>() {
                                            set_status_code.set(val);
                                        }
                                    }
                                    class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 focus:outline-none focus:ring-2 focus:ring-blue-500 dark:focus:ring-blue-400 transition-colors"
                                    placeholder="200"
                                />
                                <p class="mt-1 text-xs text-gray-500 dark:text-gray-400">"Common: 200 (OK), 201 (Created), 400 (Bad Request), 404 (Not Found), 500 (Error)"</p>
                            </div>

                            // Headers
                            <div>
                                <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                                    "Response Headers (one per line)"
                                </label>
                                <textarea
                                    prop:value=move || headers_text.get()
                                    on:input=move |ev| set_headers_text.set(event_target_value(&ev))
                                    rows="5"
                                    class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 focus:outline-none focus:ring-2 focus:ring-blue-500 dark:focus:ring-blue-400 font-mono text-sm transition-colors"
                                    placeholder="Content-Type: application/json\nX-Custom-Header: value"
                                />
                                <p class="mt-1 text-xs text-gray-500 dark:text-gray-400">"Format: Header-Name: value (one per line)"</p>
                            </div>

                            // Body
                            <div>
                                <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                                    "Response Body"
                                </label>
                                <textarea
                                    prop:value=move || body_text.get()
                                    on:input=move |ev| set_body_text.set(event_target_value(&ev))
                                    rows="8"
                                    class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 focus:outline-none focus:ring-2 focus:ring-blue-500 dark:focus:ring-blue-400 font-mono text-sm transition-colors"
                                    placeholder="{\"status\": \"success\", \"message\": \"Hello World\"}"
                                />
                                <p class="mt-1 text-xs text-gray-500 dark:text-gray-400">"Leave empty for no response body"</p>
                            </div>
                        </div>

                        <div class="flex gap-3 justify-end mt-6">
                            <button
                                on:click=move |_| on_cancel()
                                class="px-4 py-2 bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 rounded-md hover:bg-gray-200 dark:hover:bg-gray-600 transition-colors"
                            >
                                "Cancel"
                            </button>
                            <button
                                on:click=handle_save
                                class="px-4 py-2 bg-blue-600 dark:bg-blue-500 text-white rounded-md hover:bg-blue-700 dark:hover:bg-blue-600 transition-colors"
                            >
                                "Save Configuration"
                            </button>
                        </div>
                    </div>
                </div>
            }
        })}
    }
}
