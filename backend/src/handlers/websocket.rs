use axum::{
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use uuid::Uuid;

use crate::{AppState, middleware};

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    middleware::AuthUser(user_id): middleware::AuthUser,
) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state, user_id))
}

async fn handle_socket(mut socket: WebSocket, state: AppState, user_id: Uuid) {
    // Send initial connection message
    let connected_msg = common::websocket::WsMessage::Connected;
    if let Ok(json) = serde_json::to_string(&connected_msg) {
        if socket.send(Message::Text(json.into())).await.is_err() {
            return;
        }
    } else {
        return;
    }

    // Subscribe to broadcast channel for new requests
    let mut rx = state.request_tx.subscribe();

    // Get user's subdomains to filter messages (mutable to add new subdomains)
    let mut user_subdomains: Vec<uuid::Uuid> =
        match sqlx::query_as::<_, (uuid::Uuid,)>("SELECT id FROM subdomains WHERE user_id = $1")
            .bind(user_id)
            .fetch_all(&state.db)
            .await
        {
            Ok(subdomains) => subdomains.into_iter().map(|(id,)| id).collect(),
            Err(_) => vec![],
        };

    loop {
        tokio::select! {
            // Handle incoming WebSocket messages from client
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Ping(data))) => {
                        if socket.send(Message::Pong(data)).await.is_err() {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            // Handle broadcast messages from request capture
            broadcast_msg = rx.recv() => {
                match broadcast_msg {
                    Ok(msg) => {
                        // Parse the typed message
                        if let Ok(ws_msg) = serde_json::from_str::<common::websocket::WsMessage>(&msg) {
                            let should_send = match &ws_msg {
                                common::websocket::WsMessage::NewRequest { subdomain_id, .. } => {
                                    // Check if request is for user's subdomain
                                    user_subdomains.contains(subdomain_id)
                                }
                                common::websocket::WsMessage::SubdomainCreated { subdomain } => {
                                    // Check if subdomain belongs to this user
                                    if subdomain.user_id == user_id {
                                        // Add new subdomain to the filter list
                                        user_subdomains.push(subdomain.id);
                                        true
                                    } else {
                                        false
                                    }
                                }
                                _ => false,
                            };

                            if should_send
                                && socket.send(Message::Text(msg.into())).await.is_err()
                            {
                                break;
                            }
                        }
                    }
                    Err(_) => break, // Channel closed or lagged
                }
            }
        }
    }
}
