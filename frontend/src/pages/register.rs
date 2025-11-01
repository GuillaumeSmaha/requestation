use crate::api;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

#[component]
pub fn Register() -> impl IntoView {
    let (username, set_username) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (error, set_error) = signal(None::<String>);
    let (loading, set_loading) = signal(false);

    let navigate = use_navigate();
    let navigate_clone = navigate.clone();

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

    Effect::new(move |_| {
        let nav = navigate_clone.clone();
        spawn_local(async move {
            // Check if user is already logged in and redirect to dashboard
            if api::get_me().await.is_ok() {
                if let Some(window) = web_sys::window() {
                    let _ = window.location().set_href("/dashboard");
                }
                return;
            }

            if let Ok(config) = api::get_auth_providers().await {
                // Redirect to login if registration is disabled or username/password login is disabled
                if !config.enable_registration || !config.enable_username_password_login {
                    nav("/login", Default::default());
                }
            }
        });
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        set_loading.set(true);
        set_error.set(None);

        let username_val = username.get();
        let email_val = email.get();
        let password_val = password.get();

        let email_opt = if email_val.is_empty() {
            None
        } else {
            Some(email_val)
        };
        let navigate = navigate.clone();

        spawn_local(async move {
            match api::register(username_val, password_val, email_opt).await {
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
                        "Create your account"
                    </h2>
                </div>
                <form class="mt-8 space-y-6" on:submit=on_submit>
                    <div class="rounded-md shadow-sm space-y-4">
                        <div>
                            <label for="username" class="block text-sm font-medium text-gray-700 dark:text-gray-300">"Username"</label>
                            <input
                                id="username"
                                name="username"
                                type="text"
                                required
                                class="mt-1 appearance-none relative block w-full px-3 py-2 border border-gray-300 dark:border-gray-600 placeholder-gray-500 dark:placeholder-gray-400 text-gray-900 dark:text-gray-100 bg-white dark:bg-gray-700 rounded-md focus:outline-none focus:ring-blue-500 dark:focus:ring-blue-400 focus:border-blue-500 dark:focus:border-blue-400 sm:text-sm transition-colors"
                                placeholder="Username"
                                prop:value=username
                                on:input=move |ev| set_username.set(event_target_value(&ev))
                            />
                        </div>
                        <div>
                            <label for="email" class="block text-sm font-medium text-gray-700 dark:text-gray-300">"Email (optional)"</label>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                class="mt-1 appearance-none relative block w-full px-3 py-2 border border-gray-300 dark:border-gray-600 placeholder-gray-500 dark:placeholder-gray-400 text-gray-900 dark:text-gray-100 bg-white dark:bg-gray-700 rounded-md focus:outline-none focus:ring-blue-500 dark:focus:ring-blue-400 focus:border-blue-500 dark:focus:border-blue-400 sm:text-sm transition-colors"
                                placeholder="email@example.com"
                                prop:value=email
                                on:input=move |ev| set_email.set(event_target_value(&ev))
                            />
                        </div>
                        <div>
                            <label for="password" class="block text-sm font-medium text-gray-700 dark:text-gray-300">"Password"</label>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                required
                                class="mt-1 appearance-none relative block w-full px-3 py-2 border border-gray-300 dark:border-gray-600 placeholder-gray-500 dark:placeholder-gray-400 text-gray-900 dark:text-gray-100 bg-white dark:bg-gray-700 rounded-md focus:outline-none focus:ring-blue-500 dark:focus:ring-blue-400 focus:border-blue-500 dark:focus:border-blue-400 sm:text-sm transition-colors"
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
                            {move || if loading.get() { "Creating account..." } else { "Create account" }}
                        </button>
                    </div>

                    <div class="text-center">
                        <A href="/login" attr:class="text-blue-600 dark:text-blue-400 hover:text-blue-500 dark:hover:text-blue-300 transition-colors">
                            "Already have an account? Sign in"
                        </A>
                    </div>
                </form>
            </div>
        </div>
    }
}
