use crate::metadata::PluginConfig;
use crate::plugin::PluginError;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use tracing::{debug, info};

/// Plugin configuration manager
pub struct PluginConfigManager {
    config_dir: PathBuf,
    configs: HashMap<String, PluginConfig>,
}

impl PluginConfigManager {
    pub fn new(config_dir: PathBuf) -> Self {
        Self {
            config_dir,
            configs: HashMap::new(),
        }
    }

    /// Load configuration for a specific plugin
    pub fn load_plugin_config(&mut self, plugin_name: &str) -> Result<PluginConfig, PluginError> {
        let config_path = self.config_dir.join(format!("{}.yaml", plugin_name));
        let config_path_json = self.config_dir.join(format!("{}.json", plugin_name));

        let config = if config_path.exists() {
            self.load_from_yaml(&config_path)?
        } else if config_path_json.exists() {
            self.load_from_json(&config_path_json)?
        } else {
            debug!("No config found for plugin {}, using default", plugin_name);
            PluginConfig::default()
        };

        self.configs.insert(plugin_name.to_string(), config.clone());
        Ok(config)
    }

    /// Load configuration from YAML file
    fn load_from_yaml(&self, path: &PathBuf) -> Result<PluginConfig, PluginError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| PluginError::ConfigurationError(format!("Failed to read config: {}", e)))?;

        let config: PluginConfig = serde_yaml::from_str(&content)
            .map_err(|e| PluginError::ConfigurationError(format!("Failed to parse YAML config: {}", e)))?;

        Ok(config)
    }

    /// Load configuration from JSON file
    fn load_from_json(&self, path: &PathBuf) -> Result<PluginConfig, PluginError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| PluginError::ConfigurationError(format!("Failed to read config: {}", e)))?;

        let config: PluginConfig = serde_json::from_str(&content)
            .map_err(|e| PluginError::ConfigurationError(format!("Failed to parse JSON config: {}", e)))?;

        Ok(config)
    }

    /// Save configuration for a specific plugin
    pub fn save_plugin_config(&self, plugin_name: &str, config: &PluginConfig) -> Result<(), PluginError> {
        let config_path = self.config_dir.join(format!("{}.yaml", plugin_name));

        let content = serde_yaml::to_string(config)
            .map_err(|e| PluginError::ConfigurationError(format!("Failed to serialize config: {}", e)))?;

        std::fs::write(&config_path, content)
            .map_err(|e| PluginError::ConfigurationError(format!("Failed to write config: {}", e)))?;

        info!("Saved configuration for plugin: {}", plugin_name);
        Ok(())
    }

    /// Get configuration for a plugin
    pub fn get_config(&self, plugin_name: &str) -> Option<PluginConfig> {
        self.configs.get(plugin_name).cloned()
    }

    /// Update configuration for a plugin
    pub fn update_config(&mut self, plugin_name: &str, config: PluginConfig) {
        self.configs.insert(plugin_name.to_string(), config);
    }

    /// Validate configuration against a schema
    pub fn validate_config(&self, config: &PluginConfig, _schema: &Value) -> Result<(), PluginError> {
        // Basic validation - in production, use jsonschema crate
        if let Some(obj) = config.config.get("required") {
            if let Some(required) = obj.as_array() {
                for field in required {
                    if let Some(field_name) = field.as_str() {
                        if !config.config.contains_key(field_name) {
                            return Err(PluginError::ConfigurationError(format!(
                                "Missing required field: {}",
                                field_name
                            )));
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Load all plugin configurations from the config directory
    pub fn load_all_configs(&mut self) -> Result<HashMap<String, PluginConfig>, PluginError> {
        let mut all_configs = HashMap::new();

        if !self.config_dir.exists() {
            debug!("Config directory does not exist, creating: {}", self.config_dir.display());
            std::fs::create_dir_all(&self.config_dir)
                .map_err(|e| PluginError::ConfigurationError(format!("Failed to create config dir: {}", e)))?;
            return Ok(all_configs);
        }

        let entries = std::fs::read_dir(&self.config_dir)
            .map_err(|e| PluginError::ConfigurationError(format!("Failed to read config dir: {}", e)))?;

        for entry in entries {
            let entry = entry.map_err(|e| PluginError::ConfigurationError(format!("Failed to read entry: {}", e)))?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "yaml" || ext == "json") {
                let plugin_name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .ok_or_else(|| PluginError::ConfigurationError("Invalid config filename".to_string()))?;

                let config = if path.extension().map_or(false, |ext| ext == "yaml") {
                    self.load_from_yaml(&path)?
                } else {
                    self.load_from_json(&path)?
                };

                all_configs.insert(plugin_name.to_string(), config);
            }
        }

        self.configs = all_configs.clone();
        Ok(all_configs)
    }
}

impl Default for PluginConfigManager {
    fn default() -> Self {
        Self::new(PathBuf::from("./config/plugins"))
    }
}
