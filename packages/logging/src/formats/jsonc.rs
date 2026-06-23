use crate::logger::LogEntry;
use serde_json::json;

pub struct JsoncFormatter;

impl JsoncFormatter {
    pub fn format(entry: &LogEntry) -> String {
        let mut obj = json!({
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
        }

        // JSONC format allows comments, so we add a trailing comment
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
