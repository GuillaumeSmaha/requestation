use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::{HttpRequest, Subdomain};

/// WebSocket message types
/// All messages follow the pattern: {"type": "...", "data": {...}}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WsMessage {
    #[serde(rename = "connected")]
    Connected,

    #[serde(rename = "new_request")]
    NewRequest {
        subdomain_id: Uuid,
        request_id: Uuid,
        request: HttpRequest,
    },

    #[serde(rename = "subdomain_created")]
    SubdomainCreated { subdomain: Subdomain },
}
