use std::sync::Arc;
use crate::authz::{Authorization, AuthorizationError, Permission, PolicyDecision};

/// Custom authorization plugin interface
pub trait AuthorizationPlugin: Send + Sync {
    /// Get the plugin name
    fn name(&self) -> &str;
    
    /// Get the plugin version
    fn version(&self) -> &str;
    
    /// Authorize a request
    fn authorize(&self, user_id: &str, permission: &Permission) -> Result<bool, AuthorizationError>;
    
    /// Evaluate a policy
    fn evaluate_policy(&self, user_id: &str, resource: &str, action: &str) -> Result<PolicyDecision, AuthorizationError>;
    
    /// Check if the plugin can handle a specific resource
    fn can_handle(&self, resource: &str) -> bool;
}

/// Plugin-based authorization implementation
pub struct PluginAuthorizer {
    plugin: Arc<dyn AuthorizationPlugin>,
}

impl PluginAuthorizer {
    /// Create a new plugin-based authorizer
    pub fn new(plugin: Arc<dyn AuthorizationPlugin>) -> Self {
        Self { plugin }
    }
    
    /// Get the underlying plugin
    pub fn plugin(&self) -> &Arc<dyn AuthorizationPlugin> {
        &self.plugin
    }
}

impl Authorization for PluginAuthorizer {
    fn authorize(&self, user_id: &str, permission: &Permission) -> Result<bool, AuthorizationError> {
        self.plugin.authorize(user_id, permission)
    }
    
    fn has_role(&self, _user_id: &str, _role: &str) -> Result<bool, AuthorizationError> {
        // Plugin-based authorization may not support roles
        Ok(false)
    }
    
    fn get_user_roles(&self, _user_id: &str) -> Result<Vec<String>, AuthorizationError> {
        // Plugin-based authorization may not support roles
        Ok(Vec::new())
    }
    
    fn get_user_permissions(&self, _user_id: &str) -> Result<Vec<Permission>, AuthorizationError> {
        // Plugin-based authorization may not support listing permissions
        Ok(Vec::new())
    }
    
    fn evaluate_policy(&self, user_id: &str, resource: &str, action: &str) -> Result<PolicyDecision, AuthorizationError> {
        self.plugin.evaluate_policy(user_id, resource, action)
    }
    
    fn clone_box(&self) -> Box<dyn Authorization> {
        Box::new(self.clone())
    }
}

impl Clone for PluginAuthorizer {
    fn clone(&self) -> Self {
        Self {
            plugin: Arc::clone(&self.plugin),
        }
    }
}

/// Registry for authorization plugins
#[derive(Clone, Default)]
pub struct AuthorizationPluginRegistry {
    plugins: Vec<Arc<dyn AuthorizationPlugin>>,
}

impl AuthorizationPluginRegistry {
    /// Create a new plugin registry
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
        }
    }
    
    /// Register a plugin
    pub fn register(&mut self, plugin: Arc<dyn AuthorizationPlugin>) {
        self.plugins.push(plugin);
    }
    
    /// Unregister a plugin by name
    pub fn unregister(&mut self, name: &str) {
        self.plugins.retain(|p| p.name() != name);
    }
    
    /// Get a plugin by name
    pub fn get(&self, name: &str) -> Option<&Arc<dyn AuthorizationPlugin>> {
        self.plugins.iter().find(|p| p.name() == name)
    }
    
    /// Get all plugins
    pub fn all(&self) -> Vec<&Arc<dyn AuthorizationPlugin>> {
        self.plugins.iter().collect()
    }
    
    /// Find a plugin that can handle a resource
    pub fn find_handler(&self, resource: &str) -> Option<&Arc<dyn AuthorizationPlugin>> {
        self.plugins.iter().find(|p| p.can_handle(resource))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    struct TestPlugin {
        name: String,
        version: String,
    }
    
    impl AuthorizationPlugin for TestPlugin {
        fn name(&self) -> &str {
            &self.name
        }
        
        fn version(&self) -> &str {
            &self.version
        }
        
        fn authorize(&self, _user_id: &str, permission: &Permission) -> Result<bool, AuthorizationError> {
            // Simple test: allow all read operations
            Ok(permission.action == "read")
        }
        
        fn evaluate_policy(&self, _user_id: &str, _resource: &str, action: &str) -> Result<PolicyDecision, AuthorizationError> {
            if action == "read" {
                Ok(PolicyDecision::Allow)
            } else {
                Ok(PolicyDecision::Deny)
            }
        }
        
        fn can_handle(&self, resource: &str) -> bool {
            resource == "tasks"
        }
    }
    
    #[test]
    fn test_plugin_authorizer() {
        let plugin = Arc::new(TestPlugin {
            name: "test-plugin".to_string(),
            version: "1.0.0".to_string(),
        });
        
        let authorizer = PluginAuthorizer::new(plugin);
        
        let read_perm = Permission::allow("tasks".to_string(), "read".to_string());
        let write_perm = Permission::allow("tasks".to_string(), "write".to_string());
        
        assert!(authorizer.authorize("user1", &read_perm).unwrap());
        assert!(!authorizer.authorize("user1", &write_perm).unwrap());
    }
    
    #[test]
    fn test_plugin_registry() {
        let mut registry = AuthorizationPluginRegistry::new();
        
        let plugin = Arc::new(TestPlugin {
            name: "test-plugin".to_string(),
            version: "1.0.0".to_string(),
        });
        
        registry.register(plugin);
        
        assert!(registry.get("test-plugin").is_some());
        assert_eq!(registry.all().len(), 1);
    }
    
    #[test]
    fn test_plugin_find_handler() {
        let mut registry = AuthorizationPluginRegistry::new();
        
        let plugin = Arc::new(TestPlugin {
            name: "test-plugin".to_string(),
            version: "1.0.0".to_string(),
        });
        
        registry.register(plugin);
        
        assert!(registry.find_handler("tasks").is_some());
        assert!(registry.find_handler("resources").is_none());
    }
    
    #[test]
    fn test_plugin_unregister() {
        let mut registry = AuthorizationPluginRegistry::new();
        
        let plugin = Arc::new(TestPlugin {
            name: "test-plugin".to_string(),
            version: "1.0.0".to_string(),
        });
        
        registry.register(plugin);
        registry.unregister("test-plugin");
        
        assert!(registry.get("test-plugin").is_none());
    }
}
