use crate::communication::{
    CommunicationProtocol, PluginCommunicationManager, PluginMessage, PluginMessageResponse,
};
use crate::lifecycle::PluginLifecycleManager;
use crate::metadata::{PluginConfig, PluginManifest};
use crate::plugin::{Plugin, PluginCapability, PluginError, PluginHealth, PluginMetadata, PluginState};
use crate::registry::PluginRegistry;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Mock plugin for testing
struct MockPlugin {
    metadata: PluginMetadata,
    state: PluginState,
    should_fail: bool,
}

impl MockPlugin {
    fn new(name: String) -> Self {
        let metadata = PluginMetadata::new(
            name.clone(),
            "1.0.0".to_string(),
            "Test Author".to_string(),
            "Test plugin".to_string(),
            "MIT".to_string(),
        );

        Self {
            metadata,
            state: PluginState::Unloaded,
            should_fail: false,
        }
    }

    fn with_failure(mut self) -> Self {
        self.should_fail = true;
        self
    }
}

#[async_trait]
impl Plugin for MockPlugin {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    async fn load(&mut self) -> Result<(), PluginError> {
        if self.should_fail {
            return Err(PluginError::LoadError("Mock load failure".to_string()));
        }
        self.state = PluginState::Loaded;
        Ok(())
    }

    async fn initialize(&mut self, _config: serde_json::Value) -> Result<(), PluginError> {
        if self.should_fail {
            return Err(PluginError::InitializationError("Mock init failure".to_string()));
        }
        self.state = PluginState::Ready;
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), PluginError> {
        if self.should_fail {
            return Err(PluginError::ShutdownError("Mock shutdown failure".to_string()));
        }
        self.state = PluginState::Unloaded;
        Ok(())
    }

    async fn health_check(&self) -> Result<PluginHealth, PluginError> {
        if self.should_fail {
            return Err(PluginError::HealthCheckError("Mock health check failure".to_string()));
        }
        match self.state {
            PluginState::Ready | PluginState::Running => Ok(PluginHealth::Healthy),
            PluginState::Error(ref msg) => Ok(PluginHealth::Unhealthy(msg.clone())),
            _ => Ok(PluginHealth::Unknown),
        }
    }

    fn state(&self) -> PluginState {
        self.state.clone()
    }

    fn capabilities(&self) -> Vec<PluginCapability> {
        vec![PluginCapability {
            name: "test".to_string(),
            version: "1.0.0".to_string(),
            description: "Test capability".to_string(),
            parameters: HashMap::new(),
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_plugin_lifecycle() {
        let mut plugin = MockPlugin::new("test-plugin".to_string());

        // Test initial state
        assert_eq!(plugin.state(), PluginState::Unloaded);

        // Test load
        plugin.load().await.unwrap();
        assert_eq!(plugin.state(), PluginState::Loaded);

        // Test initialize
        plugin.initialize(serde_json::Value::Null).await.unwrap();
        assert_eq!(plugin.state(), PluginState::Ready);

        // Test health check
        let health = plugin.health_check().await.unwrap();
        assert_eq!(health, PluginHealth::Healthy);

        // Test shutdown
        plugin.shutdown().await.unwrap();
        assert_eq!(plugin.state(), PluginState::Unloaded);
    }

    #[tokio::test]
    async fn test_plugin_failure() {
        let mut plugin = MockPlugin::new("failing-plugin".to_string()).with_failure();

        // Test load failure
        assert!(plugin.load().await.is_err());

        // Test initialize failure
        assert!(plugin.initialize(serde_json::Value::Null).await.is_err());

        // Test shutdown failure
        assert!(plugin.shutdown().await.is_err());

        // Test health check failure
        assert!(plugin.health_check().await.is_err());
    }

    #[tokio::test]
    async fn test_plugin_registry() {
        let registry = PluginRegistry::new();
        let plugin = Arc::new(RwLock::new(MockPlugin::new("test-plugin".to_string())));

        // Test registration
        let manifest = PluginManifest {
            name: "test-plugin".to_string(),
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            description: "Test".to_string(),
            license: "MIT".to_string(),
            homepage: None,
            repository: None,
            entry_point: "test.so".to_string(),
            capabilities: vec![],
            dependencies: vec![],
            config_schema: None,
            hot_reload: false,
        };

        registry.register_plugin(plugin, manifest).await.unwrap();

        // Test retrieval
        let retrieved = registry.get_plugin("test-plugin").await.unwrap();
        let retrieved_plugin = retrieved.read().await;
        assert_eq!(retrieved_plugin.metadata().name, "test-plugin");

        // Test listing
        let plugins = registry.list_plugins().await;
        assert_eq!(plugins.len(), 1);
        assert!(plugins.contains(&"test-plugin".to_string()));

        // Test unregistration
        registry.unregister_plugin("test-plugin").await.unwrap();
        assert!(registry.get_plugin("test-plugin").await.is_err());
    }

    #[tokio::test]
    async fn test_plugin_lifecycle_manager() {
        let manager = PluginLifecycleManager::new();
        let plugin1 = Arc::new(RwLock::new(MockPlugin::new("plugin1".to_string())));
        let plugin2 = Arc::new(RwLock::new(MockPlugin::new("plugin2".to_string())));

        manager.add_plugin(plugin1).await;
        manager.add_plugin(plugin2).await;

        // Test load all
        manager.load_all().await.unwrap();

        // Test initialize all
        let configs = vec![PluginConfig::default(), PluginConfig::default()];
        manager.initialize_all(configs).await.unwrap();

        // Test health check
        let health_results = manager.check_health_all().await;
        assert_eq!(health_results.len(), 2);

        // Test get states
        let states = manager.get_states().await;
        assert_eq!(states.len(), 2);

        // Test shutdown all
        manager.shutdown_all().await.unwrap();
    }

    #[tokio::test]
    async fn test_plugin_communication() {
        let comm_manager = PluginCommunicationManager::new();
        let plugin = Arc::new(RwLock::new(MockPlugin::new("test-plugin".to_string())));

        comm_manager.register_plugin("test-plugin".to_string(), plugin).await;

        let message = PluginMessage::new(
            "source".to_string(),
            "test-plugin".to_string(),
            serde_json::json!({"test": "data"}),
        );

        // Note: This will fail because MockPlugin doesn't implement handle_message
        // This is expected behavior
        let result = comm_manager.send_message(message).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_plugin_config() {
        let config = PluginConfig::new()
            .with_config("key1".to_string(), serde_json::json!("value1"))
            .with_env("ENV_VAR".to_string(), "value".to_string());

        assert_eq!(config.config.len(), 1);
        assert_eq!(config.environment.len(), 1);

        let value: String = config.get("key1").unwrap();
        assert_eq!(value, "value1");

        let env_value = config.get_env("ENV_VAR").unwrap();
        assert_eq!(env_value, "value");
    }

    #[test]
    fn test_plugin_metadata() {
        let metadata = PluginMetadata::new(
            "test-plugin".to_string(),
            "1.0.0".to_string(),
            "Test Author".to_string(),
            "Test plugin".to_string(),
            "MIT".to_string(),
        )
        .with_homepage("https://example.com".to_string())
        .with_repository("https://github.com/test".to_string());

        assert_eq!(metadata.name, "test-plugin");
        assert_eq!(metadata.version, "1.0.0");
        assert_eq!(metadata.homepage, Some("https://example.com".to_string()));
        assert_eq!(metadata.repository, Some("https://github.com/test".to_string()));
    }

    #[test]
    fn test_plugin_message() {
        let message = PluginMessage::new(
            "source".to_string(),
            "target".to_string(),
            serde_json::json!({"data": "test"}),
        )
        .with_protocol(CommunicationProtocol::Http)
        .with_correlation_id("test-id".to_string());

        assert_eq!(message.source, "source");
        assert_eq!(message.target, "target");
        assert_eq!(message.protocol, CommunicationProtocol::Http);
        assert_eq!(message.correlation_id, Some("test-id".to_string()));
    }

    #[test]
    fn test_plugin_message_response() {
        let response = PluginMessageResponse::success(
            "source".to_string(),
            "target".to_string(),
            serde_json::json!({"result": "ok"}),
        )
        .with_correlation_id("test-id".to_string());

        assert!(response.success);
        assert_eq!(response.source, "source");
        assert_eq!(response.correlation_id, Some("test-id".to_string()));

        let error_response = PluginMessageResponse::error("source".to_string(), "target".to_string(), "test error".to_string());
        assert!(!error_response.success);
        assert_eq!(error_response.error, Some("test error".to_string()));
    }
}
