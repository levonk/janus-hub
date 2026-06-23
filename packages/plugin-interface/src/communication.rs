use crate::plugin::{Plugin, PluginError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Communication protocol types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CommunicationProtocol {
    Http,
    WebSocket,
    Grpc,
    Internal,
}

impl std::fmt::Display for CommunicationProtocol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommunicationProtocol::Http => write!(f, "HTTP"),
            CommunicationProtocol::WebSocket => write!(f, "WebSocket"),
            CommunicationProtocol::Grpc => write!(f, "gRPC"),
            CommunicationProtocol::Internal => write!(f, "Internal"),
        }
    }
}

/// Plugin message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMessage {
    pub source: String,
    pub target: String,
    pub protocol: CommunicationProtocol,
    pub payload: serde_json::Value,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub correlation_id: Option<String>,
}

impl PluginMessage {
    pub fn new(source: String, target: String, payload: serde_json::Value) -> Self {
        Self {
            source,
            target,
            protocol: CommunicationProtocol::Internal,
            payload,
            timestamp: chrono::Utc::now(),
            correlation_id: None,
        }
    }

    pub fn with_protocol(mut self, protocol: CommunicationProtocol) -> Self {
        self.protocol = protocol;
        self
    }

    pub fn with_correlation_id(mut self, correlation_id: String) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }
}

/// Plugin message response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMessageResponse {
    pub source: String,
    pub target: String,
    pub success: bool,
    pub payload: serde_json::Value,
    pub error: Option<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub correlation_id: Option<String>,
}

impl PluginMessageResponse {
    pub fn success(source: String, target: String, payload: serde_json::Value) -> Self {
        Self {
            source,
            target,
            success: true,
            payload,
            error: None,
            timestamp: chrono::Utc::now(),
            correlation_id: None,
        }
    }

    pub fn error(source: String, target: String, error: String) -> Self {
        Self {
            source,
            target,
            success: false,
            payload: serde_json::Value::Null,
            error: Some(error),
            timestamp: chrono::Utc::now(),
            correlation_id: None,
        }
    }

    pub fn with_correlation_id(mut self, correlation_id: String) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }
}

/// Plugin communication manager
pub struct PluginCommunicationManager {
    plugins: Arc<RwLock<HashMap<String, Arc<RwLock<dyn Plugin>>>>>,
    message_handlers: HashMap<String, Box<dyn Fn(PluginMessage) -> PluginMessageResponse + Send + Sync>>,
}

impl PluginCommunicationManager {
    pub fn new() -> Self {
        Self {
            plugins: Arc::new(RwLock::new(HashMap::new())),
            message_handlers: HashMap::new(),
        }
    }

    /// Register a plugin for communication
    pub async fn register_plugin(&self, name: String, plugin: Arc<RwLock<dyn Plugin>>) {
        let mut plugins = self.plugins.write().await;
        plugins.insert(name, plugin);
    }

    /// Send a message to a specific plugin
    pub async fn send_message(&self, message: PluginMessage) -> Result<PluginMessageResponse, PluginError> {
        let plugins = self.plugins.read().await;
        let target_plugin = plugins
            .get(&message.target)
            .ok_or_else(|| PluginError::NotFound(message.target.clone()))?;

        let mut plugin = target_plugin.write().await;
        let response_payload = plugin.handle_message(message.payload.clone()).await?;

        Ok(PluginMessageResponse::success(
            message.target.clone(),
            message.source,
            response_payload,
        )
        .with_correlation_id(
            message
                .correlation_id
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
        ))
    }

    /// Broadcast a message to all plugins
    pub async fn broadcast_message(&self, message: PluginMessage) -> Vec<PluginMessageResponse> {
        let plugins = self.plugins.read().await;
        let mut responses = Vec::new();

        for (name, plugin) in plugins.iter() {
            let mut plugin = plugin.write().await;
            let response_payload = match plugin.handle_message(message.payload.clone()).await {
                Ok(payload) => payload,
                Err(e) => {
                    responses.push(PluginMessageResponse::error(
                        name.clone(),
                        message.source.clone(),
                        e.to_string(),
                    ));
                    continue;
                }
            };

            responses.push(PluginMessageResponse::success(
                name.clone(),
                message.source.clone(),
                response_payload,
            ));
        }

        responses
    }

    /// Register a custom message handler
    pub fn register_handler<F>(&mut self, message_type: String, handler: F)
    where
        F: Fn(PluginMessage) -> PluginMessageResponse + Send + Sync + 'static,
    {
        self.message_handlers.insert(message_type, Box::new(handler));
    }

    /// Handle a message with a registered handler
    pub fn handle_with_handler(&self, message: PluginMessage) -> Option<PluginMessageResponse> {
        // Extract message type from payload
        let message_type = message
            .payload
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("default");

        self.message_handlers.get(message_type).map(|handler| handler(message))
    }
}

impl Default for PluginCommunicationManager {
    fn default() -> Self {
        Self::new()
    }
}
