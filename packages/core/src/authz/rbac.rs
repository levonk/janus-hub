use std::sync::Arc;
use crate::authz::{
    Authorization, AuthorizationError, Permission, PermissionSet, PolicyDecision,
    RoleStore, UserRoleManager,
};

/// Role-Based Access Control implementation
#[derive(Clone)]
pub struct RbacAuthorizer {
    role_store: Arc<RoleStore>,
    user_role_manager: Arc<UserRoleManager>,
}

impl RbacAuthorizer {
    /// Create a new RBAC authorizer
    pub fn new(role_store: RoleStore, user_role_manager: UserRoleManager) -> Self {
        Self {
            role_store: Arc::new(role_store),
            user_role_manager: Arc::new(user_role_manager),
        }
    }
    
    /// Get the role store
    pub fn role_store(&self) -> &RoleStore {
        &self.role_store
    }
    
    /// Get the user-role manager
    pub fn user_role_manager(&self) -> &UserRoleManager {
        &self.user_role_manager
    }
    
    /// Get effective permissions for a user (from all their roles)
    fn get_user_permission_set(&self, user_id: &str) -> Result<PermissionSet, AuthorizationError> {
        let role_ids = self.user_role_manager.get_user_roles(user_id);
        
        if role_ids.is_empty() {
            return Ok(PermissionSet::new());
        }
        
        let mut permission_set = PermissionSet::new();
        
        for role_id in role_ids {
            let role = self.role_store.get(&role_id)
                .ok_or_else(|| AuthorizationError::RoleNotFound(role_id))?;
            
            let role_permissions = role.effective_permissions(&self.role_store);
            permission_set.add_all(role_permissions.permissions().clone());
        }
        
        Ok(permission_set)
    }
}

impl Authorization for RbacAuthorizer {
    fn authorize(&self, user_id: &str, permission: &Permission) -> Result<bool, AuthorizationError> {
        let permission_set = self.get_user_permission_set(user_id)?;
        Ok(permission_set.is_granted(&permission.resource, &permission.action))
    }
    
    fn has_role(&self, user_id: &str, role: &str) -> Result<bool, AuthorizationError> {
        Ok(self.user_role_manager.has_role(user_id, role))
    }
    
    fn get_user_roles(&self, user_id: &str) -> Result<Vec<String>, AuthorizationError> {
        Ok(self.user_role_manager.get_user_roles(user_id))
    }
    
    fn get_user_permissions(&self, user_id: &str) -> Result<Vec<Permission>, AuthorizationError> {
        let permission_set = self.get_user_permission_set(user_id)?;
        Ok(permission_set.permissions().iter().cloned().collect())
    }
    
    fn evaluate_policy(&self, user_id: &str, resource: &str, action: &str) -> Result<PolicyDecision, AuthorizationError> {
        let permission_set = self.get_user_permission_set(user_id)?;
        
        if permission_set.is_granted(resource, action) {
            Ok(PolicyDecision::Allow)
        } else {
            Ok(PolicyDecision::Deny)
        }
    }
    
    fn clone_box(&self) -> Box<dyn Authorization> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authz::{PermissionEffect, Role};
    
    #[test]
    fn test_rbac_authorize() {
        let mut role_store = RoleStore::new();
        let mut user_role_manager = UserRoleManager::new();
        
        // Create roles
        let mut admin_role = Role::new("admin".to_string(), "Admin".to_string(), "Admin role".to_string());
        admin_role.add_permission(Permission::allow("tasks".to_string(), "read".to_string()));
        admin_role.add_permission(Permission::allow("tasks".to_string(), "write".to_string()));
        
        let mut user_role = Role::new("user".to_string(), "User".to_string(), "User role".to_string());
        user_role.add_permission(Permission::allow("tasks".to_string(), "read".to_string()));
        
        role_store.add(admin_role);
        role_store.add(user_role);
        
        // Assign roles
        user_role_manager.assign("user1".to_string(), "admin".to_string());
        user_role_manager.assign("user2".to_string(), "user".to_string());
        
        let authorizer = RbacAuthorizer::new(role_store, user_role_manager);
        
        // Test admin permissions
        let read_perm = Permission::allow("tasks".to_string(), "read".to_string());
        let write_perm = Permission::allow("tasks".to_string(), "write".to_string());
        
        assert!(authorizer.authorize("user1", &read_perm).unwrap());
        assert!(authorizer.authorize("user1", &write_perm).unwrap());
        
        // Test user permissions
        assert!(authorizer.authorize("user2", &read_perm).unwrap());
        assert!(!authorizer.authorize("user2", &write_perm).unwrap());
    }
    
    #[test]
    fn test_rbac_has_role() {
        let role_store = RoleStore::new();
        let mut user_role_manager = UserRoleManager::new();
        
        user_role_manager.assign("user1".to_string(), "admin".to_string());
        
        let authorizer = RbacAuthorizer::new(role_store, user_role_manager);
        
        assert!(authorizer.has_role("user1", "admin").unwrap());
        assert!(!authorizer.has_role("user1", "user").unwrap());
    }
    
    #[test]
    fn test_rbac_get_user_roles() {
        let role_store = RoleStore::new();
        let mut user_role_manager = UserRoleManager::new();
        
        user_role_manager.assign("user1".to_string(), "admin".to_string());
        user_role_manager.assign("user1".to_string(), "user".to_string());
        
        let authorizer = RbacAuthorizer::new(role_store, user_role_manager);
        
        let roles = authorizer.get_user_roles("user1").unwrap();
        assert_eq!(roles.len(), 2);
        assert!(roles.contains(&"admin".to_string()));
        assert!(roles.contains(&"user".to_string()));
    }
    
    #[test]
    fn test_rbac_evaluate_policy() {
        let mut role_store = RoleStore::new();
        let mut user_role_manager = UserRoleManager::new();
        
        let mut user_role = Role::new("user".to_string(), "User".to_string(), "User role".to_string());
        user_role.add_permission(Permission::allow("tasks".to_string(), "read".to_string()));
        
        role_store.add(user_role);
        user_role_manager.assign("user1".to_string(), "user".to_string());
        
        let authorizer = RbacAuthorizer::new(role_store, user_role_manager);
        
        assert_eq!(
            authorizer.evaluate_policy("user1", "tasks", "read").unwrap(),
            PolicyDecision::Allow
        );
        assert_eq!(
            authorizer.evaluate_policy("user1", "tasks", "write").unwrap(),
            PolicyDecision::Deny
        );
    }
    
    #[test]
    fn test_rbac_no_permissions() {
        let role_store = RoleStore::new();
        let user_role_manager = UserRoleManager::new();
        
        let authorizer = RbacAuthorizer::new(role_store, user_role_manager);
        
        let perm = Permission::allow("tasks".to_string(), "read".to_string());
        assert!(!authorizer.authorize("user1", &perm).unwrap());
    }
}
