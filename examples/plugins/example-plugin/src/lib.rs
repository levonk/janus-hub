use async_trait::async_trait;
use janus_hub_plugin_interface::{
    Plugin, PluginCapability, PluginError, PluginHealth, PluginMetadata, PluginState,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Example plugin implementation
pub struct ExamplePlugin {
    metadata: PluginMetadata,
    state: PluginState,
    config: ExamplePluginConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ExamplePluginConfig {
    message: String,
    enabled: bool,
}

impl Default for ExamplePluginConfig {
    fn default() -> Self {
        Self {
            message: "Hello from example plugin!".to_string(),
            enabled: true,
        }
    }
}

impl ExamplePlugin {
    pub fn new() -> Self {
        let metadata = PluginMetadata::new(
            "example-plugin".to_string(),
            "0.1.0".to_string(),
            "Janus-Hub Team".to_string(),
            "An example plugin demonstrating the plugin interface".to_string(),
            "MIT".to_string(),
        )
        .with_capabilities(vec![PluginCapability {
            name: "echo".to_string(),
            version: "1.0.0".to_string(),
            description: "Echo messages back to the sender".to_string(),
            parameters: {
                let mut params = HashMap::new();
                params.insert("message".to_string(), serde_json::json!("string"));
                params
            },
        }]);

        Self {
            metadata,
            state: PluginState::Unloaded,
            config: ExamplePluginConfig::default(),
        }
    }
}

#[async_trait]
impl Plugin for ExamplePlugin {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    async fn load(&mut self) -> Result<(), PluginError> {
        self.state = PluginState::Loading;
        // Simulate loading work
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        self.state = PluginState::Loaded;
        Ok(())
    }

    async fn initialize(&mut self, config: serde_json::Value) -> Result<(), PluginError> {
        self.state = PluginState::Initializing;

        // Parse configuration
        if let Ok(cfg) = serde_json::from_value::<ExamplePluginConfig>(config) {
            self.config = cfg;
        } else {
            self.config = ExamplePluginConfig::default();
        }

        // Simulate initialization work
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        self.state = PluginState::Ready;
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), PluginError> {
        self.state = PluginState::ShuttingDown;
        // Simulate shutdown work
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        self.state = PluginState::Unloaded;
        Ok(())
    }

    async fn health_check(&self) -> Result<PluginHealth, PluginError> {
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
        self.metadata.capabilities.clone()
    }

    async fn handle_message(&mut self, message: serde_json::Value) -> Result<serde_json::Value, PluginError> {
        if !self.config.enabled {
            return Err(PluginError::CommunicationError("Plugin is disabled".to_string()));
        }

        let response = serde_json::json!({
            "message": self.config.message,
            "received": message,
            "timestamp": chrono::Utc::now().to_rfc3339()
        });

        Ok(response)
    }
}

// Export the plugin creator function for dynamic loading
#[no_mangle]
pub extern "C" fn plugin_create() -> *mut dyn Plugin {
    let plugin = ExamplePlugin::new();
    Box::into_raw(Box::new(plugin))
}
