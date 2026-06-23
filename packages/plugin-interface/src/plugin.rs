use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// Plugin lifecycle errors
#[derive(Error, Debug)]
pub enum PluginError {
    #[error("Plugin failed to load: {0}")]
    LoadError(String),

    #[error("Plugin failed to initialize: {0}")]
    InitializationError(String),

    #[error("Plugin failed to shutdown: {0}")]
    ShutdownError(String),

    #[error("Plugin health check failed: {0}")]
    HealthCheckError(String),

    #[error("Plugin configuration error: {0}")]
    ConfigurationError(String),

    #[error("Plugin dependency error: {0}")]
    DependencyError(String),

    #[error("Plugin communication error: {0}")]
    CommunicationError(String),

    #[error("Plugin not found: {0}")]
    NotFound(String),

    #[error("Plugin already loaded: {0}")]
    AlreadyLoaded(String),
}

/// Plugin health status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PluginHealth {
    Healthy,
    Degraded(String),
    Unhealthy(String),
    Unknown,
}

impl std::fmt::Display for PluginHealth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PluginHealth::Healthy => write!(f, "Healthy"),
            PluginHealth::Degraded(msg) => write!(f, "Degraded: {}", msg),
            PluginHealth::Unhealthy(msg) => write!(f, "Unhealthy: {}", msg),
            PluginHealth::Unknown => write!(f, "Unknown"),
        }
    }
}

/// Plugin lifecycle state
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PluginState {
    Unloaded,
    Loading,
    Loaded,
    Initializing,
    Ready,
    Running,
    ShuttingDown,
    Error(String),
}

/// Plugin capability descriptor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginCapability {
    pub name: String,
    pub version: String,
    pub description: String,
    pub parameters: HashMap<String, serde_json::Value>,
}

/// Core plugin trait that all plugins must implement
#[async_trait]
pub trait Plugin: Send + Sync {
    /// Get plugin metadata
    fn metadata(&self) -> &PluginMetadata;

    /// Load the plugin (called before initialization)
    async fn load(&mut self) -> Result<(), PluginError>;

    /// Initialize the plugin with configuration
    async fn initialize(&mut self, config: serde_json::Value) -> Result<(), PluginError>;

    /// Shutdown the plugin gracefully
    async fn shutdown(&mut self) -> Result<(), PluginError>;

    /// Check plugin health
    async fn health_check(&self) -> Result<PluginHealth, PluginError>;

    /// Get current plugin state
    fn state(&self) -> PluginState;

    /// Get plugin capabilities
    fn capabilities(&self) -> Vec<PluginCapability>;

    /// Handle plugin communication (optional)
    async fn handle_message(&mut self, _message: serde_json::Value) -> Result<serde_json::Value, PluginError> {
        Err(PluginError::CommunicationError("Message handling not implemented".to_string()))
    }

    /// Get plugin dependencies
    fn dependencies(&self) -> Vec<String> {
        Vec::new()
    }
}

/// Plugin metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMetadata {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub license: String,
    pub homepage: Option<String>,
    pub repository: Option<String>,
    pub capabilities: Vec<PluginCapability>,
}

impl PluginMetadata {
    pub fn new(
        name: String,
        version: String,
        author: String,
        description: String,
        license: String,
    ) -> Self {
        Self {
            name,
            version,
            author,
            description,
            license,
            homepage: None,
            repository: None,
            capabilities: Vec::new(),
        }
    }

    pub fn with_homepage(mut self, homepage: String) -> Self {
        self.homepage = Some(homepage);
        self
    }

    pub fn with_repository(mut self, repository: String) -> Self {
        self.repository = Some(repository);
        self
    }

    pub fn with_capabilities(mut self, capabilities: Vec<PluginCapability>) -> Self {
        self.capabilities = capabilities;
        self
    }
}
