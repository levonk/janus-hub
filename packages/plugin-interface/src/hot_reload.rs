use crate::lifecycle::PluginLifecycleManager;
use crate::loader::PluginLoader;
use crate::metadata::PluginManifest;
use crate::plugin::PluginError;
use crate::registry::PluginRegistry;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

/// Hot reload configuration
#[derive(Debug, Clone)]
pub struct HotReloadConfig {
    pub enabled: bool,
    pub debounce_duration: Duration,
    pub watch_directories: Vec<PathBuf>,
}

impl Default for HotReloadConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            debounce_duration: Duration::from_millis(500),
            watch_directories: vec![PathBuf::from("./plugins")],
        }
    }
}

/// Hot reload manager for watching plugin changes and reloading
pub struct HotReloadManager {
    registry: Arc<PluginRegistry>,
    lifecycle_manager: Arc<PluginLifecycleManager>,
    loader: Arc<RwLock<PluginLoader>>,
    config: HotReloadConfig,
    watcher: Option<RecommendedWatcher>,
    running: Arc<RwLock<bool>>,
}

impl HotReloadManager {
    pub fn new(
        registry: Arc<PluginRegistry>,
        lifecycle_manager: Arc<PluginLifecycleManager>,
        config: HotReloadConfig,
    ) -> Self {
        Self {
            registry,
            lifecycle_manager,
            loader: Arc::new(RwLock::new(PluginLoader::new())),
            config,
            watcher: None,
            running: Arc::new(RwLock::new(false)),
        }
    }

    /// Start hot reload monitoring
    pub async fn start(&mut self) -> Result<(), PluginError> {
        if !self.config.enabled {
            info!("Hot reload is disabled in configuration");
            return Ok(());
        }

        let mut running = self.running.write().await;
        if *running {
            return Err(PluginError::LoadError("Hot reload already running".to_string()));
        }
        *running = true;
        drop(running);

        info!("Starting hot reload manager");

        // Setup file watcher
        let (tx, rx) = std::sync::mpsc::channel();

        let mut watcher: RecommendedWatcher = notify::recommended_watcher(move |res| {
            if let Err(e) = tx.send(res) {
                error!("Failed to send file watch event: {}", e);
            }
        })
        .map_err(|e| PluginError::LoadError(format!("Failed to create watcher: {}", e)))?;

        // Watch all configured directories
        for directory in &self.config.watch_directories {
            if directory.exists() {
                watcher
                    .watch(directory, RecursiveMode::Recursive)
                    .map_err(|e| {
                        PluginError::LoadError(format!("Failed to watch directory {}: {}", directory.display(), e))
                    })?;
                info!("Watching directory for hot reload: {}", directory.display());
            } else {
                warn!("Directory does not exist, skipping: {}", directory.display());
            }
        }

        self.watcher = Some(watcher);

        // Start event processing loop
        let registry = self.registry.clone();
        let lifecycle_manager = self.lifecycle_manager.clone();
        let loader = self.loader.clone();
        let config = self.config.clone();
        let running_flag = self.running.clone();

        tokio::spawn(async move {
            let mut last_reload = std::collections::HashMap::new();

            while let Ok(event) = rx.recv() {
                // Check if still running
                {
                    let running = running_flag.read().await;
                    if !*running {
                        break;
                    }
                }

                match event {
                    Ok(event) => {
                        for path in event.paths {
                            if let Some(ext) = path.extension() {
                                if ext == "yaml" || ext == "json" || ext == "dylib" || ext == "so" {
                                    let path_str = path.to_string_lossy().to_string();
                                    let now = std::time::Instant::now();

                                    // Debounce: only reload if enough time has passed since last reload
                                    if let Some(last) = last_reload.get(&path_str) {
                                        if now.duration_since(*last) < config.debounce_duration {
                                            debug!("Debouncing reload for {}", path_str);
                                            continue;
                                        }
                                    }

                                    last_reload.insert(path_str.clone(), now);

                                    info!("Detected change in {}, attempting hot reload", path_str);

                                    // Attempt to reload the plugin
                                    if let Err(e) = Self::reload_plugin(
                                        &path,
                                        &registry,
                                        &lifecycle_manager,
                                        &loader,
                                    )
                                    .await
                                    {
                                        error!("Failed to hot reload plugin: {}", e);
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        error!("File watch error: {}", e);
                    }
                }
            }
        });

        Ok(())
    }

    /// Reload a specific plugin
    async fn reload_plugin(
        path: &PathBuf,
        registry: &PluginRegistry,
        _lifecycle_manager: &PluginLifecycleManager,
        _loader: &Arc<RwLock<PluginLoader>>,
    ) -> Result<(), PluginError> {
        // Try to determine which plugin this path belongs to
        let plugin_name = Self::extract_plugin_name(path)?;

        // Check if plugin is registered
        let existing_plugin = registry.get_plugin(&plugin_name).await;
        if existing_plugin.is_err() {
            warn!("Plugin {} not found in registry, skipping reload", plugin_name);
            return Ok(());
        }

        info!("Reloading plugin: {}", plugin_name);

        // Shutdown existing plugin
        let existing_plugin = existing_plugin?;
        let mut plugin = existing_plugin.write().await;
        plugin.shutdown().await?;
        drop(plugin);

        // Unregister old plugin
        registry.unregister_plugin(&plugin_name).await?;

        // For hot reload, we need to rebuild the plugin from source
        // This is a placeholder - in production, you would:
        // 1. Rebuild the plugin
        // 2. Load the new version
        // 3. Replace the old instance
        info!("Hot reload requested for {}, rebuilding from source", plugin_name);

        // For now, just restart the existing plugin
        let existing_plugin = registry.get_plugin(&plugin_name).await?;
        let mut plugin = existing_plugin.write().await;
        plugin.shutdown().await?;
        plugin.load().await?;
        plugin.initialize(serde_json::Value::Object(serde_json::Map::new())).await?;

        info!("Successfully reloaded plugin: {}", plugin_name);
        Ok(())
    }

    /// Extract plugin name from path
    fn extract_plugin_name(path: &PathBuf) -> Result<String, PluginError> {
        // Try to get the parent directory name as plugin name
        if let Some(parent) = path.parent() {
            if let Some(name) = parent.file_name() {
                if let Some(name_str) = name.to_str() {
                    return Ok(name_str.to_string());
                }
            }
        }

        // Fallback: try to read from manifest file
        let manifest_path = if path.extension().map_or(false, |e| e == "yaml" || e == "json") {
            path.clone()
        } else {
            path.parent()
                .map(|p| p.join("plugin.yaml"))
                .ok_or_else(|| PluginError::LoadError("Cannot determine plugin name".to_string()))?
        };

        if manifest_path.exists() {
            let manifest = PluginManifest::from_file(&manifest_path)?;
            return Ok(manifest.name);
        }

        Err(PluginError::LoadError("Cannot determine plugin name".to_string()))
    }

    /// Stop hot reload monitoring
    pub async fn stop(&mut self) {
        let mut running = self.running.write().await;
        *running = false;
        self.watcher = None;
        info!("Hot reload manager stopped");
    }

    /// Manually trigger a reload for a specific plugin
    pub async fn reload_plugin_by_name(&self, plugin_name: &str) -> Result<(), PluginError> {
        info!("Manual reload requested for plugin: {}", plugin_name);

        // Get plugin manifest to find the path
        let manifest = self.registry.get_manifest(plugin_name).await?;
        let entry_point = PathBuf::from(&manifest.entry_point);

        // Reload the plugin
        Self::reload_plugin(
            &entry_point,
            &self.registry,
            &self.lifecycle_manager,
            &self.loader,
        )
        .await
    }

    /// Check if hot reload is running
    pub async fn is_running(&self) -> bool {
        let running = self.running.read().await;
        *running
    }
}

impl Default for HotReloadManager {
    fn default() -> Self {
        Self::new(
            Arc::new(PluginRegistry::new()),
            Arc::new(PluginLifecycleManager::new()),
            HotReloadConfig::default(),
        )
    }
}
