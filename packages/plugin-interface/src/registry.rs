use crate::metadata::PluginManifest;
use crate::plugin::{Plugin, PluginError, PluginHealth, PluginState};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Plugin registry for managing loaded plugins
pub struct PluginRegistry {
    plugins: RwLock<HashMap<String, Arc<RwLock<dyn Plugin>>>>,
    manifests: RwLock<HashMap<String, PluginManifest>>,
    plugin_directories: Vec<PathBuf>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: RwLock::new(HashMap::new()),
            manifests: RwLock::new(HashMap::new()),
            plugin_directories: Vec::new(),
        }
    }

    /// Add a plugin directory to search for plugins
    pub async fn add_plugin_directory(&mut self, directory: PathBuf) -> Result<(), PluginError> {
        if !directory.exists() {
            return Err(PluginError::LoadError(format!(
                "Plugin directory does not exist: {}",
                directory.display()
            )));
        }

        self.plugin_directories.push(directory);
        Ok(())
    }

    /// Discover plugins in all registered directories
    pub async fn discover_plugins(&self) -> Result<Vec<PluginManifest>, PluginError> {
        let mut discovered = Vec::new();

        for directory in &self.plugin_directories {
            let entries = std::fs::read_dir(directory)
                .map_err(|e| PluginError::LoadError(format!("Failed to read directory: {}", e)))?;

            for entry in entries {
                let entry = entry.map_err(|e| PluginError::LoadError(format!("Failed to read entry: {}", e)))?;
                let path = entry.path();

                // Look for plugin.yaml or plugin.json
                let manifest_path = path.join("plugin.yaml");
                let manifest_path_json = path.join("plugin.json");

                let manifest = if manifest_path.exists() {
                    PluginManifest::from_file(&manifest_path)?
                } else if manifest_path_json.exists() {
                    PluginManifest::from_file(&manifest_path_json)?
                } else {
                    continue;
                };

                // Validate manifest
                manifest.validate()?;

                discovered.push(manifest);
            }
        }

        Ok(discovered)
    }

    /// Register a plugin instance
    pub async fn register_plugin(
        &self,
        plugin: Arc<RwLock<dyn Plugin>>,
        manifest: PluginManifest,
    ) -> Result<(), PluginError> {
        let name = manifest.name.clone();

        // Check if plugin already registered
        {
            let plugins = self.plugins.read().await;
            if plugins.contains_key(&name) {
                return Err(PluginError::AlreadyLoaded(name));
            }
        }

        // Store plugin and manifest
        let mut plugins = self.plugins.write().await;
        let mut manifests = self.manifests.write().await;

        plugins.insert(name.clone(), plugin);
        manifests.insert(name, manifest);

        Ok(())
    }

    /// Get a plugin by name
    pub async fn get_plugin(&self, name: &str) -> Result<Arc<RwLock<dyn Plugin>>, PluginError> {
        let plugins = self.plugins.read().await;
        plugins
            .get(name)
            .cloned()
            .ok_or_else(|| PluginError::NotFound(name.to_string()))
    }

    /// Get plugin manifest
    pub async fn get_manifest(&self, name: &str) -> Result<PluginManifest, PluginError> {
        let manifests = self.manifests.read().await;
        manifests
            .get(name)
            .cloned()
            .ok_or_else(|| PluginError::NotFound(name.to_string()))
    }

    /// List all registered plugins
    pub async fn list_plugins(&self) -> Vec<String> {
        let plugins = self.plugins.read().await;
        plugins.keys().cloned().collect()
    }

    /// Unregister a plugin
    pub async fn unregister_plugin(&self, name: &str) -> Result<(), PluginError> {
        let mut plugins = self.plugins.write().await;
        let mut manifests = self.manifests.write().await;

        plugins
            .remove(name)
            .ok_or_else(|| PluginError::NotFound(name.to_string()))?;
        manifests.remove(name);

        Ok(())
    }

    /// Check health of all plugins
    pub async fn check_all_health(&self) -> HashMap<String, PluginHealth> {
        let mut health_status = HashMap::new();
        let plugins = self.plugins.read().await;

        for (name, plugin) in plugins.iter() {
            let plugin = plugin.read().await;
            let health = plugin.health_check().await.unwrap_or(PluginHealth::Unhealthy(
                "Health check failed".to_string(),
            ));
            health_status.insert(name.clone(), health);
        }

        health_status
    }

    /// Get states of all plugins
    pub async fn get_all_states(&self) -> HashMap<String, PluginState> {
        let mut states = HashMap::new();
        let plugins = self.plugins.read().await;

        for (name, plugin) in plugins.iter() {
            let plugin = plugin.read().await;
            states.insert(name.clone(), plugin.state());
        }

        states
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}
