use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationPluginConfig {
    pub name: String,
    pub version: String,
    pub enabled: bool,
}

#[async_trait]
pub trait TranslationPlugin: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    
    async fn translate_request(
        &self,
        source_protocol: &str,
        target_protocol: &str,
        request: serde_json::Value,
    ) -> Result<serde_json::Value, crate::translation::TranslationError>;
    
    async fn translate_response(
        &self,
        source_protocol: &str,
        target_protocol: &str,
        response: serde_json::Value,
    ) -> Result<serde_json::Value, crate::translation::TranslationError>;
    
    fn supports_protocol_pair(&self, source: &str, target: &str) -> bool;
}

pub struct PluginRegistry {
    plugins: Vec<Box<dyn TranslationPlugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
        }
    }
    
    pub fn register(&mut self, plugin: Box<dyn TranslationPlugin>) {
        self.plugins.push(plugin);
    }
    
    pub fn find_plugin(
        &self,
        source_protocol: &str,
        target_protocol: &str,
    ) -> Option<&dyn TranslationPlugin> {
        self.plugins
            .iter()
            .find(|p| p.supports_protocol_pair(source_protocol, target_protocol))
            .map(|p| p.as_ref())
    }
    
    pub fn list_plugins(&self) -> Vec<String> {
        self.plugins.iter().map(|p| p.name().to_string()).collect()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockPlugin {
        name: String,
    }

    #[async_trait]
    impl TranslationPlugin for MockPlugin {
        fn name(&self) -> &str {
            &self.name
        }

        fn version(&self) -> &str {
            "1.0.0"
        }

        async fn translate_request(
            &self,
            _source_protocol: &str,
            _target_protocol: &str,
            request: serde_json::Value,
        ) -> Result<serde_json::Value, crate::translation::TranslationError> {
            Ok(request)
        }

        async fn translate_response(
            &self,
            _source_protocol: &str,
            _target_protocol: &str,
            response: serde_json::Value,
        ) -> Result<serde_json::Value, crate::translation::TranslationError> {
            Ok(response)
        }

        fn supports_protocol_pair(&self, source: &str, target: &str) -> bool {
            source == "openai" && target == "anthropic"
        }
    }

    #[test]
    fn test_plugin_registry() {
        let mut registry = PluginRegistry::new();
        let plugin = Box::new(MockPlugin {
            name: "test-plugin".to_string(),
        });
        registry.register(plugin);
        
        assert_eq!(registry.list_plugins().len(), 1);
        assert!(registry.find_plugin("openai", "anthropic").is_some());
        assert!(registry.find_plugin("anthropic", "openai").is_none());
    }
}
