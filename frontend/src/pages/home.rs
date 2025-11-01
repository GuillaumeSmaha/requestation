use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

#[component]
pub fn Home() -> impl IntoView {
    let (enable_registration, set_enable_registration) = signal(true);

    // Load auth config to check if registration is enabled
    Effect::new(move |_| {
        spawn_local(async move {
            if let Ok(config) = crate::api::get_auth_providers().await {
                set_enable_registration.set(config.enable_registration);
            }
        });
    });
    view! {
        <div class="min-h-screen flex items-center justify-center bg-gradient-to-br from-blue-500 to-purple-600">
            <div class="max-w-4xl mx-auto px-4 py-16 text-center">
                <div class="flex justify-center mb-8">
                    <img src="/logo.svg" alt="Requestation Logo" class="w-48 h-48"/>
                </div>
                <h1 class="text-6xl font-bold text-white mb-6">
                    "Requestation"
                </h1>
                <p class="text-2xl text-white mb-8">
                    "HTTP Request Capture & Inspector"
                </p>
                <p class="text-lg text-white/90 mb-12 max-w-2xl mx-auto">
                    "Create custom subdomains to capture and inspect HTTP requests in real-time.
                    Perfect for webhook testing, API debugging, and development."
                </p>
                <div class="flex gap-4 justify-center">
                    <A href=move || if enable_registration.get() { "/register".to_string() } else { "/login".to_string() } attr:class="px-8 py-3 bg-white text-blue-600 rounded-lg font-semibold hover:bg-gray-100 transition">
                        "Get Started"
                    </A>
                    <A href="/login" attr:class="px-8 py-3 bg-transparent border-2 border-white text-white rounded-lg font-semibold hover:bg-white/10 transition">
                        "Login"
                    </A>
                </div>
                <div class="mt-16 grid grid-cols-1 md:grid-cols-3 gap-8 text-white">
                    <div class="p-6 bg-white/10 rounded-lg backdrop-blur">
                        <h3 class="text-xl font-bold mb-2">"Real-Time Updates"</h3>
                        <p class="text-white/80">"See requests as they arrive with WebSocket-powered live updates"</p>
                    </div>
                    <div class="p-6 bg-white/10 rounded-lg backdrop-blur">
                        <h3 class="text-xl font-bold mb-2">"Advanced Filtering"</h3>
                        <p class="text-white/80">"Filter by method, path, headers, body, and more"</p>
                    </div>
                    <div class="p-6 bg-white/10 rounded-lg backdrop-blur">
                        <h3 class="text-xl font-bold mb-2">"Custom Subdomains"</h3>
                        <p class="text-white/80">"Create multiple subdomains for different projects"</p>
                    </div>
                </div>
            </div>
        </div>
    }
}
