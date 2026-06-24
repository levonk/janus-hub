use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Permission model representing a capability on a resource
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Permission {
    /// Resource identifier (e.g., "tasks", "resources", "events")
    pub resource: String,
    
    /// Action identifier (e.g., "read", "write", "delete", "execute")
    pub action: String,
    
    /// Effect of the permission (allow or deny)
    pub effect: PermissionEffect,
    
    /// Optional conditions for the permission
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conditions: Option<PermissionConditions>,
}

/// Permission effect
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum PermissionEffect {
    Allow,
    Deny,
}

/// Conditions for permission evaluation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PermissionConditions {
    /// Optional time-based constraints
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_constraints: Option<TimeConstraints>,
    
    /// Optional attribute-based constraints
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute_constraints: Option<serde_json::Value>,
}

/// Time-based constraints
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TimeConstraints {
    /// Allowed time windows (ISO 8601 time ranges)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_windows: Option<Vec<String>>,
    
    /// Excluded time windows
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_windows: Option<Vec<String>>,
}

impl Permission {
    /// Create a new permission
    pub fn new(resource: String, action: String, effect: PermissionEffect) -> Self {
        Self {
            resource,
            action,
            effect,
            conditions: None,
        }
    }
    
    /// Create a new allow permission
    pub fn allow(resource: String, action: String) -> Self {
        Self::new(resource, action, PermissionEffect::Allow)
    }
    
    /// Create a new deny permission
    pub fn deny(resource: String, action: String) -> Self {
        Self::new(resource, action, PermissionEffect::Deny)
    }
    
    /// Add conditions to the permission
    pub fn with_conditions(mut self, conditions: PermissionConditions) -> Self {
        self.conditions = Some(conditions);
        self
    }
    
    /// Check if this permission matches a resource and action
    pub fn matches(&self, resource: &str, action: &str) -> bool {
        self.resource == resource && self.action == action
    }
    
    /// Check if this permission matches using wildcards
    pub fn matches_wildcard(&self, resource: &str, action: &str) -> bool {
        let resource_match = self.resource == "*" || self.resource == resource;
        let action_match = self.action == "*" || self.action == action;
        resource_match && action_match
    }
}

/// Permission set for efficient lookups
#[derive(Debug, Clone)]
pub struct PermissionSet {
    permissions: HashSet<Permission>,
}

impl PermissionSet {
    /// Create a new empty permission set
    pub fn new() -> Self {
        Self {
            permissions: HashSet::new(),
        }
    }
    
    /// Add a permission to the set
    pub fn add(&mut self, permission: Permission) {
        self.permissions.insert(permission);
    }
    
    /// Add multiple permissions
    pub fn add_all(&mut self, permissions: impl IntoIterator<Item = Permission>) {
        for permission in permissions {
            self.permissions.insert(permission);
        }
    }
    
    /// Check if permission is granted (allow and no deny)
    pub fn is_granted(&self, resource: &str, action: &str) -> bool {
        let mut has_allow = false;
        let mut has_deny = false;
        
        for permission in &self.permissions {
            if permission.matches_wildcard(resource, action) {
                match permission.effect {
                    PermissionEffect::Allow => has_allow = true,
                    PermissionEffect::Deny => has_deny = true,
                }
            }
        }
        
        // Default deny: need explicit allow and no deny
        has_allow && !has_deny
    }
    
    /// Get all permissions
    pub fn permissions(&self) -> &HashSet<Permission> {
        &self.permissions
    }
    
    /// Check if the set is empty
    pub fn is_empty(&self) -> bool {
        self.permissions.is_empty()
    }
}

impl Default for PermissionSet {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_permission_creation() {
        let perm = Permission::allow("tasks".to_string(), "read".to_string());
        assert_eq!(perm.resource, "tasks");
        assert_eq!(perm.action, "read");
        assert_eq!(perm.effect, PermissionEffect::Allow);
    }
    
    #[test]
    fn test_permission_matches() {
        let perm = Permission::allow("tasks".to_string(), "read".to_string());
        assert!(perm.matches("tasks", "read"));
        assert!(!perm.matches("tasks", "write"));
        assert!(!perm.matches("resources", "read"));
    }
    
    #[test]
    fn test_permission_wildcard() {
        let perm = Permission::allow("*".to_string(), "read".to_string());
        assert!(perm.matches_wildcard("tasks", "read"));
        assert!(perm.matches_wildcard("resources", "read"));
        assert!(!perm.matches_wildcard("tasks", "write"));
    }
    
    #[test]
    fn test_permission_set_granted() {
        let mut set = PermissionSet::new();
        set.add(Permission::allow("tasks".to_string(), "read".to_string()));
        assert!(set.is_granted("tasks", "read"));
        assert!(!set.is_granted("tasks", "write"));
    }
    
    #[test]
    fn test_permission_set_deny() {
        let mut set = PermissionSet::new();
        set.add(Permission::allow("tasks".to_string(), "read".to_string()));
        set.add(Permission::deny("tasks".to_string(), "read".to_string()));
        assert!(!set.is_granted("tasks", "read")); // Deny overrides allow
    }
    
    #[test]
    fn test_permission_set_default_deny() {
        let set = PermissionSet::new();
        assert!(!set.is_granted("tasks", "read")); // Default deny
    }
}
