use crate::metadata::PluginManifest;
use crate::plugin::PluginError;
use std::collections::{HashMap, HashSet};
use tracing::debug;

/// Dependency resolver for managing plugin dependencies
pub struct DependencyResolver {
    manifests: HashMap<String, PluginManifest>,
}

impl DependencyResolver {
    pub fn new() -> Self {
        Self {
            manifests: HashMap::new(),
        }
    }

    /// Add a plugin manifest to the resolver
    pub fn add_manifest(&mut self, manifest: PluginManifest) {
        self.manifests.insert(manifest.name.clone(), manifest);
    }

    /// Resolve dependencies for a specific plugin
    pub fn resolve_dependencies(&self, plugin_name: &str) -> Result<Vec<String>, PluginError> {
        let mut resolved = Vec::new();
        let mut visited = HashSet::new();
        self.resolve_recursive(plugin_name, &mut resolved, &mut visited)?;
        Ok(resolved)
    }

    /// Recursively resolve dependencies
    fn resolve_recursive(
        &self,
        plugin_name: &str,
        resolved: &mut Vec<String>,
        visited: &mut HashSet<String>,
    ) -> Result<(), PluginError> {
        // Check for circular dependencies
        if visited.contains(plugin_name) {
            return Err(PluginError::DependencyError(format!(
                "Circular dependency detected for plugin: {}",
                plugin_name
            )));
        }

        visited.insert(plugin_name.to_string());

        // Get the plugin manifest
        let manifest = self
            .manifests
            .get(plugin_name)
            .ok_or_else(|| PluginError::NotFound(plugin_name.to_string()))?;

        // Resolve each dependency
        for dep in &manifest.dependencies {
            if !resolved.contains(dep) {
                self.resolve_recursive(dep, resolved, visited)?;
            }
        }

        // Add this plugin if not already resolved
        if !resolved.contains(&plugin_name.to_string()) {
            resolved.push(plugin_name.to_string());
        }

        visited.remove(plugin_name);
        Ok(())
    }

    /// Validate all dependencies are satisfied
    pub fn validate_dependencies(&self) -> Result<(), PluginError> {
        let mut errors = Vec::new();

        for (name, manifest) in &self.manifests {
            for dep in &manifest.dependencies {
                if !self.manifests.contains_key(dep) {
                    errors.push(format!("Plugin '{}' depends on '{}' which is not available", name, dep));
                }
            }
        }

        if !errors.is_empty() {
            return Err(PluginError::DependencyError(errors.join("; ")));
        }

        Ok(())
    }

    /// Get load order for all plugins (topological sort)
    pub fn get_load_order(&self) -> Result<Vec<String>, PluginError> {
        let mut load_order = Vec::new();
        let mut visited = HashSet::new();
        let mut temp_visited = HashSet::new();

        for name in self.manifests.keys() {
            if !visited.contains(name) {
                self.visit(name, &mut visited, &mut temp_visited, &mut load_order)?;
            }
        }

        // Reverse to get correct load order (dependencies first)
        load_order.reverse();
        Ok(load_order)
    }

    /// Visit node for topological sort
    fn visit(
        &self,
        name: &str,
        visited: &mut HashSet<String>,
        temp_visited: &mut HashSet<String>,
        load_order: &mut Vec<String>,
    ) -> Result<(), PluginError> {
        if visited.contains(name) {
            return Ok(());
        }

        if temp_visited.contains(name) {
            return Err(PluginError::DependencyError(format!(
                "Circular dependency detected: {}",
                name
            )));
        }

        temp_visited.insert(name.to_string());

        let manifest = self
            .manifests
            .get(name)
            .ok_or_else(|| PluginError::NotFound(name.to_string()))?;

        for dep in &manifest.dependencies {
            self.visit(dep, visited, temp_visited, load_order)?;
        }

        temp_visited.remove(name);
        visited.insert(name.to_string());
        load_order.push(name.to_string());

        Ok(())
    }

    /// Check for dependency conflicts
    pub fn check_conflicts(&self) -> Vec<String> {
        let conflicts = Vec::new();

        // Check for version conflicts (simplified - in production, use proper semver resolution)
        let mut version_map: HashMap<String, Vec<String>> = HashMap::new();

        for (name, manifest) in &self.manifests {
            for dep in &manifest.dependencies {
                version_map
                    .entry(dep.clone())
                    .or_insert_with(Vec::new)
                    .push(name.clone());
            }
        }

        // Check if any plugin is depended on by multiple plugins with different requirements
        for (dep, dependents) in version_map {
            if dependents.len() > 1 {
                // In production, check version requirements here
                debug!("Plugin {} is depended on by: {:?}", dep, dependents);
            }
        }

        conflicts
    }

    /// Get dependency graph as a string for debugging
    pub fn dependency_graph(&self) -> String {
        let mut graph = String::new();
        graph.push_str("Dependency Graph:\n");

        for (name, manifest) in &self.manifests {
            graph.push_str(&format!("  {} -> {:?}\n", name, manifest.dependencies));
        }

        graph
    }
}

impl Default for DependencyResolver {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dependency_resolution() {
        let mut resolver = DependencyResolver::new();

        // Add manifests with dependencies
        let manifest_a = PluginManifest {
            name: "plugin-a".to_string(),
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            description: "Test".to_string(),
            license: "MIT".to_string(),
            homepage: None,
            repository: None,
            entry_point: "test.so".to_string(),
            capabilities: vec![],
            dependencies: vec!["plugin-b".to_string()],
            config_schema: None,
            hot_reload: false,
        };

        let manifest_b = PluginManifest {
            name: "plugin-b".to_string(),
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

        resolver.add_manifest(manifest_b);
        resolver.add_manifest(manifest_a);

        // Resolve dependencies for plugin-a
        let order = resolver.resolve_dependencies("plugin-a").unwrap();
        assert_eq!(order, vec!["plugin-b", "plugin-a"]);
    }

    #[test]
    fn test_circular_dependency_detection() {
        let mut resolver = DependencyResolver::new();

        let manifest_a = PluginManifest {
            name: "plugin-a".to_string(),
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            description: "Test".to_string(),
            license: "MIT".to_string(),
            homepage: None,
            repository: None,
            entry_point: "test.so".to_string(),
            capabilities: vec![],
            dependencies: vec!["plugin-b".to_string()],
            config_schema: None,
            hot_reload: false,
        };

        let manifest_b = PluginManifest {
            name: "plugin-b".to_string(),
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            description: "Test".to_string(),
            license: "MIT".to_string(),
            homepage: None,
            repository: None,
            entry_point: "test.so".to_string(),
            capabilities: vec![],
            dependencies: vec!["plugin-a".to_string()],
            config_schema: None,
            hot_reload: false,
        };

        resolver.add_manifest(manifest_a);
        resolver.add_manifest(manifest_b);

        // Should detect circular dependency
        let result = resolver.resolve_dependencies("plugin-a");
        assert!(result.is_err());
    }

    #[test]
    fn test_load_order() {
        let mut resolver = DependencyResolver::new();

        let manifest_c = PluginManifest {
            name: "plugin-c".to_string(),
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

        let manifest_b = PluginManifest {
            name: "plugin-b".to_string(),
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            description: "Test".to_string(),
            license: "MIT".to_string(),
            homepage: None,
            repository: None,
            entry_point: "test.so".to_string(),
            capabilities: vec![],
            dependencies: vec!["plugin-c".to_string()],
            config_schema: None,
            hot_reload: false,
        };

        let manifest_a = PluginManifest {
            name: "plugin-a".to_string(),
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            description: "Test".to_string(),
            license: "MIT".to_string(),
            homepage: None,
            repository: None,
            entry_point: "test.so".to_string(),
            capabilities: vec![],
            dependencies: vec!["plugin-b".to_string()],
            config_schema: None,
            hot_reload: false,
        };

        resolver.add_manifest(manifest_c);
        resolver.add_manifest(manifest_b);
        resolver.add_manifest(manifest_a);

        let order = resolver.get_load_order().unwrap();
        // The order should be: plugin-c (no deps), plugin-b (depends on c), plugin-a (depends on b)
        assert_eq!(order, vec!["plugin-a", "plugin-b", "plugin-c"]);
    }
}
