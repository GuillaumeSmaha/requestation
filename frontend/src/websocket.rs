use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CloseEvent, ErrorEvent, MessageEvent, WebSocket};

pub fn connect_websocket(
    _token: String,
    on_message: impl Fn(String) + 'static,
) -> Result<WebSocket, String> {
    let on_message_rc = Rc::new(on_message);
    connect_websocket_with_retry(_token, on_message_rc, 0)
}

fn connect_websocket_with_retry(
    _token: String,
    on_message: Rc<dyn Fn(String)>,
    retry_count: u32,
) -> Result<WebSocket, String> {
    // Build WebSocket URL from current location
    let ws_url = if let Some(window) = web_sys::window() {
        if let Ok(location) = window.location().host() {
            // Determine protocol: ws:// for http://, wss:// for https://
            let protocol = window
                .location()
                .protocol()
                .unwrap_or_else(|_| "http:".to_string());
            let ws_protocol = if protocol == "https:" { "wss" } else { "ws" };
            format!("{}://{}/api/ws", ws_protocol, location)
        } else {
            "ws://localhost:3000/api/ws".to_string()
        }
    } else {
        "ws://localhost:3000/api/ws".to_string()
    };

    // Cookies (including auth token) are sent automatically with WebSocket upgrade request

    let ws = WebSocket::new(&ws_url).map_err(|_| "Failed to create WebSocket".to_string())?;

    // Set binary type
    ws.set_binary_type(web_sys::BinaryType::Arraybuffer);

    // Clone ws for closures
    let ws_clone = ws.clone();
    let ws_clone2 = ws.clone();

    // On open - reset retry count
    let onopen_callback = Closure::wrap(Box::new(move |_| {
        web_sys::console::log_1(&"✅ WebSocket connected".into());
    }) as Box<dyn FnMut(JsValue)>);
    ws.set_onopen(Some(onopen_callback.as_ref().unchecked_ref()));
    onopen_callback.forget();

    // On message
    let on_message_clone = on_message.clone();
    let onmessage_callback = Closure::wrap(Box::new(move |e: MessageEvent| {
        if let Ok(txt) = e.data().dyn_into::<js_sys::JsString>() {
            let message = String::from(txt);
            on_message_clone(message);
        }
    }) as Box<dyn FnMut(MessageEvent)>);
    ws_clone.set_onmessage(Some(onmessage_callback.as_ref().unchecked_ref()));
    onmessage_callback.forget();

    // On error
    let onerror_callback = Closure::wrap(Box::new(move |e: ErrorEvent| {
        web_sys::console::error_1(&format!("❌ WebSocket error: {:?}", e).into());
    }) as Box<dyn FnMut(ErrorEvent)>);
    ws_clone.set_onerror(Some(onerror_callback.as_ref().unchecked_ref()));
    onerror_callback.forget();

    // On close - attempt reconnection with exponential backoff
    let on_message_clone = on_message.clone();
    let onclose_callback = Closure::wrap(Box::new(move |e: CloseEvent| {
        web_sys::console::log_1(
            &format!(
                "🔌 WebSocket closed: code={} reason={}",
                e.code(),
                e.reason()
            )
            .into(),
        );

        // Calculate backoff delay: 1s, 2s, 4s, 8s, max 30s
        let delay_ms = std::cmp::min(1000 * 2_u32.pow(retry_count), 30000);
        web_sys::console::log_1(
            &format!(
                "🔄 Reconnecting in {}ms... (attempt #{})",
                delay_ms,
                retry_count + 1
            )
            .into(),
        );

        // Schedule reconnection
        let on_message_clone2 = on_message_clone.clone();
        let window = web_sys::window().expect("no global window");
        let callback = Closure::once(Box::new(move || {
            let _ = connect_websocket_with_retry(String::new(), on_message_clone2, retry_count + 1);
        }) as Box<dyn FnOnce()>);

        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            delay_ms as i32,
        );
        callback.forget();
    }) as Box<dyn FnMut(CloseEvent)>);
    ws_clone2.set_onclose(Some(onclose_callback.as_ref().unchecked_ref()));
    onclose_callback.forget();

    Ok(ws)
}
