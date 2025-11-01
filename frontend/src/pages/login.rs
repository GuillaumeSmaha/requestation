use crate::api;
use common::auth::AuthProvider;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

#[component]
pub fn Login() -> impl IntoView {
    let (username, set_username) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (error, set_error) = signal(None::<String>);
    let (loading, set_loading) = signal(false);

    // Load auth providers and config
    let (providers, set_providers) = signal(Vec::<AuthProvider>::new());
    let (enable_username_password_login, set_enable_username_password_login) = signal(true);
    let (enable_registration, set_enable_registration) = signal(true);

    // Load and apply dark mode preference
    Effect::new(move |_| {
        if let Some(storage) = web_sys::window()
            .and_then(|w| w.local_storage().ok())
            .flatten()
        {
            if let Ok(Some(dark_mode)) = storage.get_item("dark_mode") {
                if dark_mode == "true" {
                    if let Some(document) = web_sys::window().and_then(|w| w.document()) {
                        if let Some(html) = document.document_element() {
                            let _ = html.class_list().add_1("dark");
                        }
                    }
                }
            }
        }
    });

    // Computed signal: show form if username/password enabled OR if there are LDAP providers
    let show_username_password_form = move || {
        enable_username_password_login.get()
            || providers.get().iter().any(|p| p.provider_type == "ldap")
    };

    Effect::new(move |_| {
        spawn_local(async move {
            // Check if user is already logged in and redirect to dashboard
            if api::get_me().await.is_ok() {
                if let Some(window) = web_sys::window() {
                    let _ = window.location().set_href("/dashboard");
                }
                return;
            }

            if let Ok(config) = api::get_auth_providers().await {
                // Auto-redirect if username/password disabled and only one OIDC/SAML provider
                if !config.enable_username_password_login {
                    let external_providers: Vec<_> = config
                        .providers
                        .iter()
                        .filter(|p| p.provider_type == "oidc" || p.provider_type == "saml")
                        .collect();

                    if external_providers.len() == 1 {
                        let provider = external_providers[0];
                        let auth_url = match provider.provider_type.as_str() {
                            "oidc" => format!("/api/auth/oidc/{}/authorize", provider.name),
                            "saml" => format!("/api/auth/saml/{}/authorize", provider.name),
                            _ => return,
                        };

                        // Redirect to provider authorization
                        if let Some(window) = web_sys::window() {
                            let _ = window.location().set_href(&auth_url);
                        }
                    }
                }
                set_providers.set(config.providers.clone());
                set_enable_username_password_login.set(config.enable_username_password_login);
                set_enable_registration.set(config.enable_registration);
            }
        });
    });

    let navigate = use_navigate();

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        set_loading.set(true);
        set_error.set(None);

        let username_val = username.get();
        let password_val = password.get();
        let navigate = navigate.clone();

        spawn_local(async move {
            match api::login(username_val, password_val).await {
                Ok(_) => {
                    // Cookie is set by backend as HTTP-only
                    navigate("/dashboard", Default::default());
                }
                Err(e) => {
                    set_error.set(Some(e));
                    set_loading.set(false);
                }
            }
        });
    };

    view! {
        <div class="min-h-screen flex items-center justify-center bg-gray-50 dark:bg-gray-900 py-12 px-4 sm:px-6 lg:px-8 transition-colors duration-200">
            <div class="max-w-md w-full space-y-8">
                <div>
                    <h2 class="mt-6 text-center text-3xl font-extrabold text-gray-900 dark:text-white">
                        "Sign in to your account"
                    </h2>
                </div>

                <form
                    class="mt-8 space-y-6"
                    class:hidden=move || !show_username_password_form()
                    on:submit=on_submit
                >
                    <div class="rounded-md shadow-sm -space-y-px">
                        <div>
                            <label for="username" class="sr-only">"Username"</label>
                            <input
                                id="username"
                                name="username"
                                type="text"
                                required
                                class="appearance-none rounded-none relative block w-full px-3 py-2 border border-gray-300 dark:border-gray-600 placeholder-gray-500 dark:placeholder-gray-400 text-gray-900 dark:text-gray-100 bg-white dark:bg-gray-700 rounded-t-md focus:outline-none focus:ring-blue-500 dark:focus:ring-blue-400 focus:border-blue-500 dark:focus:border-blue-400 focus:z-10 sm:text-sm transition-colors"
                                placeholder="Username"
                                prop:value=username
                                on:input=move |ev| set_username.set(event_target_value(&ev))
                            />
                        </div>
                        <div>
                            <label for="password" class="sr-only">"Password"</label>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                required
                                class="appearance-none rounded-none relative block w-full px-3 py-2 border border-gray-300 dark:border-gray-600 placeholder-gray-500 dark:placeholder-gray-400 text-gray-900 dark:text-gray-100 bg-white dark:bg-gray-700 rounded-b-md focus:outline-none focus:ring-blue-500 dark:focus:ring-blue-400 focus:border-blue-500 dark:focus:border-blue-400 focus:z-10 sm:text-sm transition-colors"
                                placeholder="Password"
                                prop:value=password
                                on:input=move |ev| set_password.set(event_target_value(&ev))
                            />
                        </div>
                    </div>

                    {move || error.get().map(|e| view! {
                        <div class="rounded-md bg-red-50 dark:bg-red-900/20 p-4 transition-colors">
                            <p class="text-sm text-red-800 dark:text-red-200">{e}</p>
                        </div>
                    })}

                    <div>
                        <button
                            type="submit"
                            disabled=move || loading.get()
                            class="group relative w-full flex justify-center py-2 px-4 border border-transparent text-sm font-medium rounded-md text-white bg-blue-600 dark:bg-blue-500 hover:bg-blue-700 dark:hover:bg-blue-600 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-blue-500 dark:focus:ring-blue-400 disabled:opacity-50 transition-colors"
                        >
                            {move || if loading.get() { "Signing in..." } else { "Sign in" }}
                        </button>
                    </div>

                    <div
                        class="text-center"
                        class:hidden=move || !enable_username_password_login.get() || !enable_registration.get()  // Only show register link if local auth and registration enabled
                    >
                        <A href="/register" attr:class="text-blue-600 dark:text-blue-400 hover:text-blue-500 dark:hover:text-blue-300 transition-colors">
                            "Don't have an account? Register"
                        </A>
                    </div>
                </form>

                // Provider buttons (only OIDC/SAML - LDAP uses username/password form)
                {move || {
                    let provider_list: Vec<AuthProvider> = providers.get()
                        .into_iter()
                        .filter(|p| p.provider_type != "ldap")
                        .collect();
                    if !provider_list.is_empty() {
                        view! {
                            <div class="mt-6">
                                <div
                                    class="relative"
                                    class:hidden=move || !show_username_password_form()  // Hide divider if no username/password form
                                >
                                    <div class="absolute inset-0 flex items-center">
                                        <div class="w-full border-t border-gray-300"></div>
                                    </div>
                                    <div class="relative flex justify-center text-sm">
                                        <span class="px-2 bg-gray-50 text-gray-500">"Or continue with"</span>
                                    </div>
                                </div>
                                <div class="mt-6 space-y-3">
                                    <For
                                        each=move || provider_list.clone()
                                        key=|p| p.name.clone()
                                        children=move |provider: AuthProvider| {
                                            let button_class = match provider.provider_type.as_str() {
                                                "oidc" => "bg-blue-600 hover:bg-blue-700",
                                                "saml" => "bg-purple-600 hover:bg-purple-700",
                                                _ => "bg-gray-600 hover:bg-gray-700",
                                            };

                                            let has_icon = provider.icon_url.is_some();
                                            let icon_url_owned = provider.icon_url.clone().unwrap_or_default();
                                            let provider_name_display = provider.name.clone();

                                            view! {
                                                <button
                                                    type="button"
                                                    class=format!("w-full flex items-center justify-center gap-2 py-2 px-4 border border-transparent text-sm font-medium rounded-md text-white {} focus:outline-none focus:ring-2 focus:ring-offset-2", button_class)
                                                    on:click=move |_| {
                                                        let provider_name = provider.name.clone();
                                                        let provider_type = provider.provider_type.clone();

                                                        match provider_type.as_str() {
                                                            "oidc" => {
                                                                // Redirect to OIDC authorization endpoint
                                                                let auth_url = format!("/api/auth/oidc/{}/authorize", urlencoding::encode(&provider_name));
                                                                let window = web_sys::window().expect("no global window");
                                                                let _ = window.location().set_href(&auth_url);
                                                            }
                                                            "saml" => {
                                                                // Redirect to SAML authorization endpoint
                                                                let auth_url = format!("/api/auth/saml/{}/authorize", urlencoding::encode(&provider_name));
                                                                let window = web_sys::window().expect("no global window");
                                                                let _ = window.location().set_href(&auth_url);
                                                            }
                                                            _ => {
                                                                set_error.set(Some(format!("Unknown provider type: {}", provider_type)));
                                                            }
                                                        }
                                                    }
                                                >
                                                    {move || if has_icon {
                                                        view! { <img src=icon_url_owned.clone() alt="" class="w-5 h-5" /> }.into_any()
                                                    } else {
                                                        ().into_any()
                                                    }}
                                                    <span>{provider_name_display}</span>
                                                </button>
                                            }
                                        }
                                    />
                                </div>
                            </div>
                        }.into_any()
                    } else {
                        view! { <div></div> }.into_any()
                    }
                }}
            </div>
        </div>
    }
}
