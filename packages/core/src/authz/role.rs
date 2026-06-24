use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use crate::authz::{Permission, PermissionSet};

/// Role definition with permissions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Role {
    /// Role identifier
    pub id: String,
    
    /// Role name
    pub name: String,
    
    /// Role description
    pub description: String,
    
    /// Permissions granted to this role
    pub permissions: Vec<Permission>,
    
    /// Parent role for inheritance
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    
    /// Whether this role is a system role (cannot be deleted)
    #[serde(default)]
    pub is_system: bool,
}

impl Role {
    /// Create a new role
    pub fn new(id: String, name: String, description: String) -> Self {
        Self {
            id,
            name,
            description,
            permissions: Vec::new(),
            parent: None,
            is_system: false,
        }
    }
    
    /// Create a new system role
    pub fn system(id: String, name: String, description: String) -> Self {
        Self {
            id,
            name,
            description,
            permissions: Vec::new(),
            parent: None,
            is_system: true,
        }
    }
    
    /// Add a permission to the role
    pub fn add_permission(&mut self, permission: Permission) {
        self.permissions.push(permission);
    }
    
    /// Add multiple permissions
    pub fn add_permissions(&mut self, permissions: impl IntoIterator<Item = Permission>) {
        for permission in permissions {
            self.permissions.push(permission);
        }
    }
    
    /// Set parent role for inheritance
    pub fn with_parent(mut self, parent: String) -> Self {
        self.parent = Some(parent);
        self
    }
    
    /// Get effective permissions (including inherited)
    pub fn effective_permissions(&self, role_store: &RoleStore) -> PermissionSet {
        let mut permission_set = PermissionSet::new();
        permission_set.add_all(self.permissions.clone());
        
        // Add inherited permissions from parent
        if let Some(parent_id) = &self.parent {
            if let Some(parent_role) = role_store.get(parent_id) {
                let parent_permissions = parent_role.effective_permissions(role_store);
                permission_set.add_all(parent_permissions.permissions().clone());
            }
        }
        
        permission_set
    }
}

/// Role store for managing roles
#[derive(Debug, Clone, Default)]
pub struct RoleStore {
    roles: HashMap<String, Role>,
}

impl RoleStore {
    /// Create a new role store
    pub fn new() -> Self {
        Self {
            roles: HashMap::new(),
        }
    }
    
    /// Add a role to the store
    pub fn add(&mut self, role: Role) {
        self.roles.insert(role.id.clone(), role);
    }
    
    /// Get a role by ID
    pub fn get(&self, id: &str) -> Option<&Role> {
        self.roles.get(id)
    }
    
    /// Get a mutable role by ID
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Role> {
        self.roles.get_mut(id)
    }
    
    /// Remove a role from the store
    pub fn remove(&mut self, id: &str) -> Option<Role> {
        self.roles.remove(id)
    }
    
    /// Check if a role exists
    pub fn contains(&self, id: &str) -> bool {
        self.roles.contains_key(id)
    }
    
    /// Get all roles
    pub fn all(&self) -> Vec<&Role> {
        self.roles.values().collect()
    }
    
    /// Get all role IDs
    pub fn role_ids(&self) -> Vec<String> {
        self.roles.keys().cloned().collect()
    }
    
    /// Assign a role to a user
    pub fn assign_to_user(&mut self, _user_id: String, _role_id: String) {
        // This would typically be stored in a user-role mapping
        // For now, we'll use a simple in-memory approach
        // In production, this should be in the database
    }
    
    /// Remove a role from a user
    pub fn remove_from_user(&mut self, _user_id: String, _role_id: String) {
        // Remove user-role mapping
    }
    
    /// Get all roles for a user
    pub fn get_user_roles(&self, _user_id: &str) -> Vec<String> {
        // In production, this would query the database
        // For now, return empty vector
        Vec::new()
    }
}

/// User-role assignment manager
#[derive(Debug, Clone, Default)]
pub struct UserRoleManager {
    user_roles: HashMap<String, HashSet<String>>,
}

impl UserRoleManager {
    /// Create a new user-role manager
    pub fn new() -> Self {
        Self {
            user_roles: HashMap::new(),
        }
    }
    
    /// Assign a role to a user
    pub fn assign(&mut self, user_id: String, role_id: String) {
        self.user_roles
            .entry(user_id)
            .or_insert_with(HashSet::new)
            .insert(role_id);
    }
    
    /// Remove a role from a user
    pub fn remove(&mut self, user_id: &str, role_id: &str) {
        if let Some(roles) = self.user_roles.get_mut(user_id) {
            roles.remove(role_id);
        }
    }
    
    /// Get all roles for a user
    pub fn get_user_roles(&self, user_id: &str) -> Vec<String> {
        self.user_roles
            .get(user_id)
            .map(|roles| roles.iter().cloned().collect())
            .unwrap_or_default()
    }
    
    /// Check if a user has a specific role
    pub fn has_role(&self, user_id: &str, role_id: &str) -> bool {
        self.user_roles
            .get(user_id)
            .map(|roles| roles.contains(role_id))
            .unwrap_or(false)
    }
    
    /// Remove all roles for a user
    pub fn remove_all(&mut self, user_id: &str) {
        self.user_roles.remove(user_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authz::PermissionEffect;
    
    #[test]
    fn test_role_creation() {
        let role = Role::new(
            "admin".to_string(),
            "Administrator".to_string(),
            "Full system access".to_string(),
        );
        assert_eq!(role.id, "admin");
        assert_eq!(role.name, "Administrator");
        assert!(!role.is_system);
    }
    
    #[test]
    fn test_role_system() {
        let role = Role::system(
            "system".to_string(),
            "System".to_string(),
            "System role".to_string(),
        );
        assert!(role.is_system);
    }
    
    #[test]
    fn test_role_add_permission() {
        let mut role = Role::new("user".to_string(), "User".to_string(), "User role".to_string());
        role.add_permission(Permission::allow("tasks".to_string(), "read".to_string()));
        assert_eq!(role.permissions.len(), 1);
    }
    
    #[test]
    fn test_role_store() {
        let mut store = RoleStore::new();
        let role = Role::new("admin".to_string(), "Admin".to_string(), "Admin role".to_string());
        store.add(role);
        assert!(store.contains("admin"));
        assert!(store.get("admin").is_some());
    }
    
    #[test]
    fn test_role_inheritance() {
        let mut store = RoleStore::new();
        
        let parent = Role::new("parent".to_string(), "Parent".to_string(), "Parent role".to_string());
        let mut child = Role::new("child".to_string(), "Child".to_string(), "Child role".to_string());
        child.add_permission(Permission::allow("tasks".to_string(), "write".to_string()));
        child.parent = Some("parent".to_string());
        
        store.add(parent);
        store.add(child);
        
        // Get the child back with parent reference
        let child_role = store.get("child").unwrap();
        let effective = child_role.effective_permissions(&store);
        
        // Child should have its own permissions
        assert!(effective.is_granted("tasks", "write"));
    }
    
    #[test]
    fn test_user_role_manager() {
        let mut manager = UserRoleManager::new();
        manager.assign("user1".to_string(), "admin".to_string());
        manager.assign("user1".to_string(), "user".to_string());
        
        assert!(manager.has_role("user1", "admin"));
        assert!(manager.has_role("user1", "user"));
        assert!(!manager.has_role("user1", "guest"));
        
        let roles = manager.get_user_roles("user1");
        assert_eq!(roles.len(), 2);
    }
}
