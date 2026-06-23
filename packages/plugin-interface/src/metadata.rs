use crate::plugin::{PluginCapability, PluginError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Plugin manifest loaded from plugin directory
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub license: String,
    pub homepage: Option<String>,
    pub repository: Option<String>,
    pub entry_point: String,
    pub capabilities: Vec<PluginCapability>,
    pub dependencies: Vec<String>,
    pub config_schema: Option<serde_json::Value>,
    pub hot_reload: bool,
}

impl PluginManifest {
    pub fn from_file(path: &PathBuf) -> Result<Self, PluginError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| PluginError::LoadError(format!("Failed to read manifest: {}", e)))?;

        let manifest: Self = serde_yaml::from_str(&content)
            .map_err(|e| PluginError::LoadError(format!("Failed to parse manifest: {}", e)))?;

        Ok(manifest)
    }

    pub fn validate(&self) -> Result<(), PluginError> {
        if self.name.is_empty() {
            return Err(PluginError::LoadError("Plugin name cannot be empty".to_string()));
        }

        if self.version.is_empty() {
            return Err(PluginError::LoadError("Plugin version cannot be empty".to_string()));
        }

        if self.entry_point.is_empty() {
            return Err(PluginError::LoadError("Plugin entry point cannot be empty".to_string()));
        }

        // Validate version format (semver)
        semver::Version::parse(&self.version)
            .map_err(|e| PluginError::LoadError(format!("Invalid version format: {}", e)))?;

        Ok(())
    }
}

/// Plugin configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    pub enabled: bool,
    pub config: HashMap<String, serde_json::Value>,
    pub environment: HashMap<String, String>,
}

impl PluginConfig {
    pub fn new() -> Self {
        Self {
            enabled: true,
            config: HashMap::new(),
            environment: HashMap::new(),
        }
    }

    pub fn with_config(mut self, key: String, value: serde_json::Value) -> Self {
        self.config.insert(key, value);
        self
    }

    pub fn with_env(mut self, key: String, value: String) -> Self {
        self.environment.insert(key, value);
        self
    }

    pub fn get<T>(&self, key: &str) -> Result<T, PluginError>
    where
        T: for<'de> Deserialize<'de>,
    {
        self.config
            .get(key)
            .ok_or_else(|| PluginError::ConfigurationError(format!("Config key '{}' not found", key)))
            .and_then(|v| {
                serde_json::from_value(v.clone()).map_err(|e| {
                    PluginError::ConfigurationError(format!("Failed to parse config '{}': {}", key, e))
                })
            })
    }

    pub fn get_env(&self, key: &str) -> Result<String, PluginError> {
        self.environment
            .get(key)
            .cloned()
            .ok_or_else(|| PluginError::ConfigurationError(format!("Env var '{}' not found", key)))
    }
}

impl Default for PluginConfig {
    fn default() -> Self {
        Self::new()
    }
}
