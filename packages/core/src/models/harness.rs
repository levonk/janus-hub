use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

// Harness model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Harness {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub harness_config: serde_json::Value,
    pub enabled: bool,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateHarness {
    pub name: String,
    pub description: Option<String>,
    pub harness_config: serde_json::Value,
    pub enabled: bool,
    pub metadata: serde_json::Value,
}

// Harness Run model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarnessRun {
    pub id: String,
    pub harness_id: String,
    pub status: HarnessStatus,
    pub input_data: Option<serde_json::Value>,
    pub output_data: Option<serde_json::Value>,
    pub error_message: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum HarnessStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateHarnessRun {
    pub harness_id: String,
    pub status: HarnessStatus,
    pub input_data: Option<serde_json::Value>,
    pub output_data: Option<serde_json::Value>,
    pub error_message: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

// Harness State model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarnessState {
    pub id: String,
    pub harness_run_id: String,
    pub state_key: String,
    pub state_value: serde_json::Value,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateHarnessState {
    pub harness_run_id: String,
    pub state_key: String,
    pub state_value: serde_json::Value,
}