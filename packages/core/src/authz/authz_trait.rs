use crate::authz::{Permission, PolicyDecision};

/// Core authorization trait for pluggable authorization systems
pub trait Authorization: Send + Sync {
    /// Check if a user has permission to perform an action on a resource
    fn authorize(&self, user_id: &str, permission: &Permission) -> Result<bool, AuthorizationError>;
    
    /// Check if a user has a specific role
    fn has_role(&self, user_id: &str, role: &str) -> Result<bool, AuthorizationError>;
    
    /// Get all roles for a user
    fn get_user_roles(&self, user_id: &str) -> Result<Vec<String>, AuthorizationError>;
    
    /// Get all permissions for a user (from all their roles)
    fn get_user_permissions(&self, user_id: &str) -> Result<Vec<Permission>, AuthorizationError>;
    
    /// Evaluate a policy decision
    fn evaluate_policy(&self, user_id: &str, resource: &str, action: &str) -> Result<PolicyDecision, AuthorizationError>;
    
    /// Clone for Arc conversion
    fn clone_box(&self) -> Box<dyn Authorization>;
}

impl Clone for Box<dyn Authorization> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

/// Authorization errors
#[derive(Debug, thiserror::Error)]
pub enum AuthorizationError {
    #[error("User not found: {0}")]
    UserNotFound(String),
    
    #[error("Role not found: {0}")]
    RoleNotFound(String),
    
    #[error("Permission not found: {0}")]
    PermissionNotFound(String),
    
    #[error("Policy evaluation failed: {0}")]
    PolicyEvaluationFailed(String),
    
    #[error("Authorization configuration error: {0}")]
    ConfigError(String),
    
    #[error("Cache error: {0}")]
    CacheError(String),
    
    #[error("Database error: {0}")]
    DatabaseError(String),
    
    #[error("Unauthorized access")]
    Unauthorized,
    
    #[error("Internal authorization error: {0}")]
    Internal(String),
}
