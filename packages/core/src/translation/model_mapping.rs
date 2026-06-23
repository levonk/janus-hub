use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelMapping {
    pub openai_to_anthropic: HashMap<String, String>,
    pub anthropic_to_openai: HashMap<String, String>,
}

impl ModelMapping {
    pub fn new() -> Self {
        let mut openai_to_anthropic = HashMap::new();
        let mut anthropic_to_openai = HashMap::new();

        // Default mappings
        openai_to_anthropic.insert("gpt-4".to_string(), "claude-3-opus-20240229".to_string());
        openai_to_anthropic.insert("gpt-4-turbo".to_string(), "claude-3-opus-20240229".to_string());
        openai_to_anthropic.insert("gpt-4o".to_string(), "claude-3-opus-20240229".to_string());
        openai_to_anthropic.insert("gpt-3.5-turbo".to_string(), "claude-3-sonnet-20240229".to_string());
        openai_to_anthropic.insert("gpt-3.5-turbo-16k".to_string(), "claude-3-sonnet-20240229".to_string());

        anthropic_to_openai.insert("claude-3-opus-20240229".to_string(), "gpt-4".to_string());
        anthropic_to_openai.insert("claude-3-sonnet-20240229".to_string(), "gpt-3.5-turbo".to_string());
        anthropic_to_openai.insert("claude-3-haiku-20240307".to_string(), "gpt-3.5-turbo".to_string());

        ModelMapping {
            openai_to_anthropic,
            anthropic_to_openai,
        }
    }

    pub fn map_openai_to_anthropic(&self, openai_model: &str) -> Option<String> {
        self.openai_to_anthropic.get(openai_model).cloned()
    }

    pub fn map_anthropic_to_openai(&self, anthropic_model: &str) -> Option<String> {
        self.anthropic_to_openai.get(anthropic_model).cloned()
    }

    pub fn add_mapping(&mut self, openai: String, anthropic: String) {
        self.openai_to_anthropic.insert(openai.clone(), anthropic.clone());
        self.anthropic_to_openai.insert(anthropic, openai);
    }

    pub fn from_yaml(yaml_content: &str) -> Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(yaml_content)
    }

    pub fn to_yaml(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }
}

impl Default for ModelMapping {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_mappings() {
        let mapping = ModelMapping::new();
        assert_eq!(
            mapping.map_openai_to_anthropic("gpt-4"),
            Some("claude-3-opus-20240229".to_string())
        );
        assert_eq!(
            mapping.map_anthropic_to_openai("claude-3-opus-20240229"),
            Some("gpt-4".to_string())
        );
    }

    #[test]
    fn test_add_mapping() {
        let mut mapping = ModelMapping::new();
        mapping.add_mapping("custom-model".to_string(), "custom-anthropic".to_string());
        assert_eq!(
            mapping.map_openai_to_anthropic("custom-model"),
            Some("custom-anthropic".to_string())
        );
    }

    #[test]
    fn test_unknown_model() {
        let mapping = ModelMapping::new();
        assert!(mapping.map_openai_to_anthropic("unknown-model").is_none());
    }
}
