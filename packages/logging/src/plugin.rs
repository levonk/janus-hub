use crate::error::LogResult;
use crate::logger::{Logger, LogLevel, LogEntry};
use async_trait::async_trait;
use janus_hub_plugin_interface::{Plugin, PluginMetadata, PluginState, PluginHealth, PluginCapability, PluginError};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Logging plugin that implements the Plugin trait
pub struct LoggingPlugin {
    metadata: PluginMetadata,
    state: Arc<Mutex<PluginState>>,
    logger: Arc<Mutex<Box<dyn Logger>>>,
}

impl LoggingPlugin {
    pub fn new(logger: Box<dyn Logger>) -> Self {
        let capabilities = vec![
            PluginCapability {
                name: "logging".to_string(),
                version: "1.0".to_string(),
                description: "Core logging functionality".to_string(),
                parameters: HashMap::new(),
            },
            PluginCapability {
                name: "error_tracking".to_string(),
                version: "1.0".to_string(),
                description: "Error tracking integration".to_string(),
                parameters: HashMap::new(),
            },
        ];

        let metadata = PluginMetadata::new(
            "logging-plugin".to_string(),
            "0.1.0".to_string(),
            "Janus-Hub Team".to_string(),
            "Core logging plugin for Janus-Hub".to_string(),
            "MIT".to_string(),
        ).with_capabilities(capabilities);

        Self {
            metadata,
            state: Arc::new(Mutex::new(PluginState::Unloaded)),
            logger: Arc::new(Mutex::new(logger)),
        }
    }

    pub async fn log(&self, entry: LogEntry) -> LogResult<()> {
        let logger = self.logger.lock().await;
        logger.log(entry).await
    }

    pub async fn set_log_level(&self, level: LogLevel) -> LogResult<()> {
        let mut logger = self.logger.lock().await;
        logger.set_level(level);
        Ok(())
    }
}

#[async_trait]
impl Plugin for LoggingPlugin {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    async fn load(&mut self) -> Result<(), PluginError> {
        let mut state = self.state.lock().await;
        *state = PluginState::Loaded;
        Ok(())
    }

    async fn initialize(&mut self, _config: serde_json::Value) -> Result<(), PluginError> {
        let mut state = self.state.lock().await;
        *state = PluginState::Ready;
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), PluginError> {
        let mut state = self.state.lock().await;
        *state = PluginState::Unloaded;
        Ok(())
    }

    async fn health_check(&self) -> Result<PluginHealth, PluginError> {
        let state = self.state.lock().await;
        Ok(match *state {
            PluginState::Ready | PluginState::Running => PluginHealth::Healthy,
            PluginState::Error(ref msg) => PluginHealth::Unhealthy(msg.clone()),
            _ => PluginHealth::Unknown,
        })
    }

    fn state(&self) -> PluginState {
        // Return a snapshot of the current state
        // In a real implementation, this would need to handle the async lock differently
        PluginState::Unloaded
    }

    fn capabilities(&self) -> Vec<PluginCapability> {
        self.metadata.capabilities.clone()
    }

    async fn handle_message(&mut self, message: serde_json::Value) -> Result<serde_json::Value, PluginError> {
        // Handle logging-specific messages
        if let Some(level) = message.get("level").and_then(|v| v.as_str()) {
            if let Some(msg) = message.get("message").and_then(|v| v.as_str()) {
                let log_level = level.parse::<LogLevel>()
                    .map_err(|e| PluginError::ConfigurationError(format!("Invalid log level: {}", e)))?;
                
                let mut context = HashMap::new();
                if let Some(ctx) = message.get("context").and_then(|v| v.as_object()) {
                    for (k, v) in ctx {
                        if let Some(s) = v.as_str() {
                            context.insert(k.clone(), s.to_string());
                        }
                    }
                }

                let entry = LogEntry {
                    timestamp: chrono::Utc::now(),
                    level: log_level,
                    message: msg.to_string(),
                    context,
                    module: message.get("module").and_then(|v| v.as_str()).map(|s| s.to_string()),
                    request_id: message.get("request_id").and_then(|v| v.as_str()).map(|s| s.to_string()),
                    user_id: message.get("user_id").and_then(|v| v.as_str()).map(|s| s.to_string()),
                };

                self.log(entry).await
                    .map_err(|e| PluginError::CommunicationError(format!("Logging failed: {}", e)))?;
                return Ok(serde_json::json!({"status": "logged"}));
            }
        }

        Ok(serde_json::json!({"status": "unknown_message"}))
    }
}

/// Plugin factory for creating logging plugins
pub struct LoggingPluginFactory;

impl LoggingPluginFactory {
    pub fn create_file_backend_plugin(file_path: std::path::PathBuf, level: LogLevel) -> LogResult<LoggingPlugin> {
        let backend = crate::backends::FileBackend::new(file_path, level)?;
        Ok(LoggingPlugin::new(Box::new(backend)))
    }

    pub async fn create_sqlite_backend_plugin(database_url: String, level: LogLevel) -> LogResult<LoggingPlugin> {
        let backend = crate::backends::SqliteBackend::new(&database_url, level).await?;
        Ok(LoggingPlugin::new(Box::new(backend)))
    }
}
