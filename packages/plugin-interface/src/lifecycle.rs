use crate::metadata::PluginConfig;
use crate::plugin::{Plugin, PluginError, PluginHealth, PluginState};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, info};

/// Plugin lifecycle manager for handling plugin state transitions
pub struct PluginLifecycleManager {
    plugins: Arc<RwLock<Vec<Arc<RwLock<dyn Plugin>>>>>,
}

impl PluginLifecycleManager {
    pub fn new() -> Self {
        Self {
            plugins: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Add a plugin to the lifecycle manager
    pub async fn add_plugin(&self, plugin: Arc<RwLock<dyn Plugin>>) {
        let mut plugins = self.plugins.write().await;
        plugins.push(plugin);
    }

    /// Load all plugins
    pub async fn load_all(&self) -> Result<(), PluginError> {
        let plugins = self.plugins.read().await;

        for plugin in plugins.iter() {
            let mut plugin = plugin.write().await;
            let name = plugin.metadata().name.clone();

            info!("Loading plugin: {}", name);
            plugin.load().await.map_err(|e| {
                error!("Failed to load plugin {}: {}", name, e);
                e
            })?;

            debug!("Plugin {} loaded successfully", name);
        }

        Ok(())
    }

    /// Initialize all plugins with their configurations
    pub async fn initialize_all(&self, configs: Vec<PluginConfig>) -> Result<(), PluginError> {
        let plugins = self.plugins.read().await;

        if configs.len() != plugins.len() {
            return Err(PluginError::InitializationError(
                "Config count does not match plugin count".to_string(),
            ));
        }

        for (plugin, config) in plugins.iter().zip(configs.iter()) {
            let mut plugin = plugin.write().await;
            let name = plugin.metadata().name.clone();

            info!("Initializing plugin: {}", name);

            let config_value = serde_json::to_value(config)
                .map_err(|e| PluginError::ConfigurationError(format!("Failed to serialize config: {}", e)))?;

            plugin.initialize(config_value).await.map_err(|e| {
                error!("Failed to initialize plugin {}: {}", name, e);
                e
            })?;

            debug!("Plugin {} initialized successfully", name);
        }

        Ok(())
    }

    /// Shutdown all plugins gracefully
    pub async fn shutdown_all(&self) -> Result<(), PluginError> {
        let plugins = self.plugins.read().await;

        // Shutdown in reverse order (LIFO) for dependency management
        for plugin in plugins.iter().rev() {
            let mut plugin = plugin.write().await;
            let name = plugin.metadata().name.clone();

            info!("Shutting down plugin: {}", name);
            plugin.shutdown().await.map_err(|e| {
                error!("Failed to shutdown plugin {}: {}", name, e);
                e
            })?;

            debug!("Plugin {} shut down successfully", name);
        }

        Ok(())
    }

    /// Check health of all plugins
    pub async fn check_health_all(&self) -> Vec<(String, PluginHealth)> {
        let plugins = self.plugins.read().await;
        let mut health_results = Vec::new();

        for plugin in plugins.iter() {
            let plugin = plugin.read().await;
            let name = plugin.metadata().name.clone();

            let health = plugin.health_check().await.unwrap_or_else(|e| {
                error!("Health check failed for plugin {}: {}", name, e);
                PluginHealth::Unhealthy(e.to_string())
            });

            health_results.push((name, health));
        }

        health_results
    }

    /// Get states of all plugins
    pub async fn get_states(&self) -> Vec<(String, PluginState)> {
        let plugins = self.plugins.read().await;
        let mut states = Vec::new();

        for plugin in plugins.iter() {
            let plugin = plugin.read().await;
            let name = plugin.metadata().name.clone();
            states.push((name, plugin.state()));
        }

        states
    }

    /// Restart a specific plugin
    pub async fn restart_plugin(&self, plugin_name: &str) -> Result<(), PluginError> {
        let plugins = self.plugins.read().await;

        // Find the plugin by name and clone the Arc
        let target_plugin = {
            let mut found = None;
            for plugin_arc in plugins.iter() {
                let plugin_ref = plugin_arc.read().await;
                if plugin_ref.metadata().name == plugin_name {
                    found = Some(plugin_arc.clone());
                    break;
                }
            }
            found.ok_or_else(|| PluginError::NotFound(plugin_name.to_string()))?
        };

        drop(plugins);

        let mut plugin = target_plugin.write().await;

        info!("Restarting plugin: {}", plugin_name);
        plugin.shutdown().await?;
        plugin.load().await?;
        plugin.initialize(serde_json::Value::Object(serde_json::Map::new())).await?;

        debug!("Plugin {} restarted successfully", plugin_name);
        Ok(())
    }
}

impl Default for PluginLifecycleManager {
    fn default() -> Self {
        Self::new()
    }
}
