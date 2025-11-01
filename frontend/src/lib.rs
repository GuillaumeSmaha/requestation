mod api;
mod config;
mod pages;
mod websocket;

use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, path};
use wasm_bindgen::prelude::*;

use pages::{dashboard::Dashboard, home::Home, login::Login, register::Register};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Title text="Requestation - HTTP Request Capture"/>
        <Router>
            <main class="min-h-screen bg-gray-50">
                <Routes fallback=|| "Page not found">
                    <Route path=path!("/") view=Home/>
                    <Route path=path!("/login") view=Login/>
                    <Route path=path!("/register") view=Register/>
                    <Route path=path!("/dashboard") view=Dashboard/>
                </Routes>
            </main>
        </Router>
    }
}

#[wasm_bindgen]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(|| {
        view! { <App/> }
    })
}
