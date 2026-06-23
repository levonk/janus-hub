use serde::Serialize;

/// Anthropic API request structure
#[derive(Debug, Clone, Serialize)]
pub struct AnthropicRequest {
    pub model: String,
    pub messages: Vec<AnthropicMessage>,
    pub max_tokens: u32,
    pub temperature: Option<f32>,
    pub top_p: Option<f32>,
    pub top_k: Option<u32>,
    pub stop_sequences: Option<Vec<String>>,
    pub stream: Option<bool>,
    pub tools: Option<Vec<AnthropicTool>>,
    pub tool_choice: Option<AnthropicToolChoice>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicMessage {
    pub role: String,
    pub content: AnthropicContent,
}

#[derive(Debug, Clone, Serialize)]
pub enum AnthropicContent {
    Text(String),
    Multiple(Vec<AnthropicContentBlock>),
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicContentBlock {
    pub content_type: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicTool {
    pub tool_type: String,
    pub name: String,
    pub description: String,
    pub input_schema: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize)]
pub enum AnthropicToolChoice {
    Auto { type_: String, auto: bool },
    Any { type_: String, any: bool },
    Tool { type_: String, name: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicToolUseBlock {
    pub block_type: String,
    pub id: String,
    pub name: String,
    pub input: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicToolResultBlock {
    pub block_type: String,
    pub tool_use_id: String,
    pub content: String,
    pub is_error: Option<bool>,
}

/// Anthropic API response structure
#[derive(Debug, Clone, Serialize)]
pub struct AnthropicResponse {
    pub id: String,
    pub response_type: String,
    pub role: String,
    pub content: Vec<AnthropicContentBlock>,
    pub stop_reason: String,
    pub model: String,
    pub usage: AnthropicUsage,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicUsage {
    pub input_tokens: u32,
    pub output_tokens: u32,
}

/// Anthropic streaming response event
#[derive(Debug, Clone, Serialize)]
pub struct AnthropicStreamEvent {
    pub event_type: String,
    pub message: Option<AnthropicStreamMessage>,
    pub delta: Option<AnthropicStreamDelta>,
    pub content_block: Option<AnthropicContentBlock>,
    pub content_block_delta: Option<AnthropicContentBlockDelta>,
    pub usage: Option<AnthropicUsage>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicStreamMessage {
    pub id: String,
    pub message_type: String,
    pub role: String,
    pub content: Vec<AnthropicContentBlock>,
    pub model: String,
    pub stop_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicStreamDelta {
    pub delta_type: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicContentBlockDelta {
    pub delta_type: String,
    pub delta: AnthropicDelta,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnthropicDelta {
    pub delta_type: String,
    pub text: String,
}
