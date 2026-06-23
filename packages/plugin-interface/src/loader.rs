use crate::metadata::PluginManifest;
use crate::plugin::{Plugin, PluginError};
use libloading::{Library, Symbol};
use std::path::PathBuf;
use tracing::{debug, info, warn};

/// Plugin loader for dynamic loading of plugin libraries
pub struct PluginLoader {
    loaded_libraries: Vec<Library>,
}

impl PluginLoader {
    pub fn new() -> Self {
        Self {
            loaded_libraries: Vec::new(),
        }
    }

    /// Load a plugin from a manifest file
    pub fn load_from_manifest(&mut self, manifest: &PluginManifest) -> Result<Box<dyn Plugin>, PluginError> {
        let plugin_dir = std::env::current_dir()
            .map_err(|e| PluginError::LoadError(format!("Failed to get current directory: {}", e)))?;

        let entry_point = plugin_dir.join(&manifest.entry_point);

        if !entry_point.exists() {
            return Err(PluginError::LoadError(format!(
                "Plugin entry point not found: {}",
                entry_point.display()
            )));
        }

        self.load_from_path(&entry_point, manifest)
    }

    /// Load a plugin from a specific path
    pub fn load_from_path(
        &mut self,
        path: &PathBuf,
        manifest: &PluginManifest,
    ) -> Result<Box<dyn Plugin>, PluginError> {
        info!("Loading plugin: {} from {}", manifest.name, path.display());

        // Load the dynamic library
        let library = unsafe {
            Library::new(path)
                .map_err(|e| PluginError::LoadError(format!("Failed to load library: {}", e)))?
        };

        // Get the plugin creator function
        let creator: Symbol<fn() -> *mut dyn Plugin> = unsafe {
            library
                .get(b"plugin_create")
                .map_err(|e| PluginError::LoadError(format!("Failed to find plugin_create symbol: {}", e)))?
        };

        // Create the plugin instance
        let plugin_ptr = creator();
        let plugin = unsafe { Box::from_raw(plugin_ptr) };

        // Keep the library loaded
        self.loaded_libraries.push(library);

        debug!("Successfully loaded plugin: {}", manifest.name);
        Ok(plugin)
    }

    /// Load a plugin from a directory (auto-discover manifest)
    pub fn load_from_directory(&mut self, directory: &PathBuf) -> Result<Box<dyn Plugin>, PluginError> {
        let manifest_path = directory.join("plugin.yaml");
        let manifest_path_json = directory.join("plugin.json");

        let manifest = if manifest_path.exists() {
            PluginManifest::from_file(&manifest_path)?
        } else if manifest_path_json.exists() {
            PluginManifest::from_file(&manifest_path_json)?
        } else {
            return Err(PluginError::LoadError(format!(
                "No plugin manifest found in directory: {}",
                directory.display()
            )));
        };

        manifest.validate()?;
        self.load_from_manifest(&manifest)
    }

    /// Unload all loaded libraries
    pub fn unload_all(&mut self) {
        warn!("Unloading {} plugin libraries", self.loaded_libraries.len());
        self.loaded_libraries.clear();
    }
}

impl Default for PluginLoader {
    fn default() -> Self {
        Self::new()
    }
}

// Safety: The library is kept alive as long as the loader exists
unsafe impl Send for PluginLoader {}
unsafe impl Sync for PluginLoader {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_loader_creation() {
        let loader = PluginLoader::new();
        assert_eq!(loader.loaded_libraries.len(), 0);
    }
}
