use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

// Event model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub event_type: String,
    pub source: String,
    pub payload: serde_json::Value,
    pub correlation_id: Option<String>,
    pub processed: bool,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub processed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEvent {
    pub event_type: String,
    pub source: String,
    pub payload: serde_json::Value,
    pub correlation_id: Option<String>,
}

// Event Stub model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventStub {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub event_type: String,
    pub handler_config: serde_json::Value,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEventStub {
    pub name: String,
    pub description: Option<String>,
    pub event_type: String,
    pub handler_config: serde_json::Value,
    pub enabled: bool,
}

// Event Handler model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventHandler {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub handler_type: HandlerType,
    pub handler_config: serde_json::Value,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandlerType {
    Webhook,
    Plugin,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEventHandler {
    pub name: String,
    pub description: Option<String>,
    pub handler_type: HandlerType,
    pub handler_config: serde_json::Value,
    pub enabled: bool,
}