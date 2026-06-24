use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSocketMessage {
    #[serde(rename = "type")]
    pub message_type: String,
    pub data: serde_json::Value,
    pub id: Option<String>,
}

impl WebSocketMessage {
    pub fn new(message_type: String, data: serde_json::Value) -> Self {
        Self {
            message_type,
            data,
            id: None,
        }
    }

    pub fn with_id(mut self, id: String) -> Self {
        self.id = Some(id);
        self
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    pub fn from_json(json: impl AsRef<str>) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json.as_ref())
    }
}

pub struct WebSocketHandler {
    connections: Arc<Mutex<Vec<WebSocketConnection>>>,
}

#[derive(Clone)]
struct WebSocketConnection {
    id: String,
    // In a real implementation, we'd store the actual sender here
}

impl WebSocketHandler {
    pub fn new() -> Self {
        Self {
            connections: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub async fn handle_websocket(
        ws: WebSocketUpgrade,
        State(handler): State<Arc<WebSocketHandler>>,
    ) -> impl IntoResponse {
        ws.on_upgrade(|socket| Self::handle_socket(socket, handler))
    }

    async fn handle_socket(
        mut socket: WebSocket,
        handler: Arc<WebSocketHandler>,
    ) {
        let connection_id = uuid::Uuid::new_v4().to_string();
        
        // Add connection to the handler
        {
            let mut connections = handler.connections.lock().await;
            connections.push(WebSocketConnection {
                id: connection_id.clone(),
            });
        }

        // Handle incoming messages
        while let Some(result) = socket.next().await {
            match result {
                Ok(msg) => {
                    if let Message::Close(_) = msg {
                        break;
                    }

                    if let Message::Text(text) = msg {
                        if let Ok(ws_message) = WebSocketMessage::from_json(&text.to_string()) {
                            // Process the message
                            if let Ok(response) = Self::process_message(&ws_message) {
                                if let Ok(response_json) = response.to_json() {
                                    if socket.send(Message::Text(response_json.into())).await.is_err() {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
                Err(_) => {
                    break;
                }
            }
        }

        // Remove connection from handler
        {
            let mut connections = handler.connections.lock().await;
            connections.retain(|c| c.id != connection_id);
        }
    }

    fn process_message(message: &WebSocketMessage) -> Result<WebSocketMessage, String> {
        match message.message_type.as_str() {
            "ping" => Ok(WebSocketMessage::new("pong".to_string(), serde_json::json!({}))),
            "echo" => Ok(WebSocketMessage::new("echo".to_string(), message.data.clone())),
            _ => Err(format!("Unknown message type: {}", message.message_type)),
        }
    }

    pub async fn broadcast(&self, _message: WebSocketMessage) {
        let connections = self.connections.lock().await;
        // In a real implementation, we'd broadcast to all connected clients
        let _ = connections; // Silence unused warning
    }

    pub async fn connection_count(&self) -> usize {
        let connections = self.connections.lock().await;
        connections.len()
    }
}

impl Default for WebSocketHandler {
    fn default() -> Self {
        Self::new()
    }
}