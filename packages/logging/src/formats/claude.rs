use crate::logger::LogEntry;
use serde_json::json;

pub struct ClaudeFormatter;

impl ClaudeFormatter {
    pub fn format(entry: &LogEntry) -> String {
        let mut obj = json!({
            "@type": "log",
            "@version": "1.0",
            "timestamp": entry.timestamp.to_rfc3339(),
            "level": entry.level.to_string(),
            "message": entry.message,
        });

        if let Some(obj_map) = obj.as_object_mut() {
            if !entry.context.is_empty() {
                obj_map.insert("context".to_string(), json!(entry.context));
            }
            if let Some(module) = &entry.module {
                obj_map.insert("module".to_string(), json!(module));
            }
            if let Some(request_id) = &entry.request_id {
                obj_map.insert("request_id".to_string(), json!(request_id));
            }
            if let Some(user_id) = &entry.user_id {
                obj_map.insert("user_id".to_string(), json!(user_id));
            }
            
            // Claude Code specific fields
            obj_map.insert("agent".to_string(), json!("janus-hub"));
            obj_map.insert("session_id".to_string(), json!(uuid::Uuid::new_v4().to_string()));
        }

        format!("{}\n", obj.to_string())
    }

    pub fn format_batch(entries: &[LogEntry]) -> String {
        entries
            .iter()
            .map(|entry| Self::format(entry))
            .collect::<Vec<_>>()
            .join("")
    }
}
