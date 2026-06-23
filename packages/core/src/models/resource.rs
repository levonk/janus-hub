use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

// MCP Tool model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpTool {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub server_url: Option<String>,
    pub server_name: Option<String>,
    pub tool_schema: serde_json::Value,
    pub version: Option<String>,
    pub enabled: bool,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMcpTool {
    pub name: String,
    pub description: Option<String>,
    pub server_url: Option<String>,
    pub server_name: Option<String>,
    pub tool_schema: serde_json::Value,
    pub version: Option<String>,
    pub enabled: bool,
    pub metadata: serde_json::Value,
}

// Skill model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub version: String,
    pub skill_path: String,
    pub skill_type: SkillType,
    pub enabled: bool,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SkillType {
    Builtin,
    Custom,
    Community,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSkill {
    pub name: String,
    pub description: Option<String>,
    pub version: String,
    pub skill_path: String,
    pub skill_type: SkillType,
    pub enabled: bool,
    pub metadata: serde_json::Value,
}

// Knowledge model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Knowledge {
    pub id: String,
    pub title: String,
    pub content: String,
    pub knowledge_type: Option<String>,
    pub source: Option<String>,
    pub tags: Vec<String>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateKnowledge {
    pub title: String,
    pub content: String,
    pub knowledge_type: Option<String>,
    pub source: Option<String>,
    pub tags: Vec<String>,
    pub metadata: serde_json::Value,
}