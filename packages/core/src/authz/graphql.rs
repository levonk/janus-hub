use std::sync::Arc;
use crate::authz::{Authorization, AuthorizationError, Permission};

/// GraphQL authorization context
#[derive(Clone)]
pub struct GraphQLAuthorization {
    authorizer: Arc<dyn Authorization>,
}

impl GraphQLAuthorization {
    /// Create a new GraphQL authorization wrapper
    pub fn new(authorizer: Arc<dyn Authorization>) -> Self {
        Self { authorizer }
    }
    
    /// Get the underlying authorizer
    pub fn authorizer(&self) -> &Arc<dyn Authorization> {
        &self.authorizer
    }
    
    /// Check if a user can access a GraphQL field
    pub fn can_access_field(
        &self,
        user_id: &str,
        type_name: &str,
        field_name: &str,
    ) -> Result<bool, AuthorizationError> {
        // Construct permission from GraphQL type and field
        let resource = format!("graphql:{}", type_name);
        let action = format!("field:{}", field_name);
        
        let permission = Permission::allow(resource, action);
        self.authorizer.authorize(user_id, &permission)
    }
    
    /// Check if a user can execute a GraphQL operation
    pub fn can_execute_operation(
        &self,
        user_id: &str,
        operation_type: &str,
    ) -> Result<bool, AuthorizationError> {
        let resource = "graphql".to_string();
        let action = format!("operation:{}", operation_type);
        
        let permission = Permission::allow(resource, action);
        self.authorizer.authorize(user_id, &permission)
    }
    
    /// Check if a user can access a specific type
    pub fn can_access_type(
        &self,
        user_id: &str,
        type_name: &str,
    ) -> Result<bool, AuthorizationError> {
        let resource = format!("graphql:{}", type_name);
        let action = "read".to_string();
        
        let permission = Permission::allow(resource, action);
        self.authorizer.authorize(user_id, &permission)
    }
    
    /// Filter fields based on user permissions
    pub fn filter_fields(
        &self,
        user_id: &str,
        type_name: &str,
        fields: &[String],
    ) -> Result<Vec<String>, AuthorizationError> {
        let mut allowed_fields = Vec::new();
        
        for field in fields {
            if self.can_access_field(user_id, type_name, field)? {
                allowed_fields.push(field.clone());
            }
        }
        
        Ok(allowed_fields)
    }
}

/// GraphQL authorization directive
pub struct AuthorizationDirective {
    required_permission: String,
}

impl AuthorizationDirective {
    /// Create a new authorization directive
    pub fn new(required_permission: String) -> Self {
        Self { required_permission }
    }
    
    /// Get the required permission
    pub fn required_permission(&self) -> &str {
        &self.required_permission
    }
    
    /// Check if a user has the required permission
    pub fn check_permission(
        &self,
        authorizer: &Arc<dyn Authorization>,
        user_id: &str,
    ) -> Result<bool, AuthorizationError> {
        // Parse the permission string (format: "resource:action")
        let parts: Vec<&str> = self.required_permission.split(':').collect();
        
        if parts.len() != 2 {
            return Err(AuthorizationError::ConfigError(
                "Invalid permission format. Expected 'resource:action'".to_string(),
            ));
        }
        
        let resource = parts[0];
        let action = parts[1];
        
        let permission = Permission::allow(resource.to_string(), action.to_string());
        authorizer.authorize(user_id, &permission)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authz::{RbacAuthorizer, RoleStore, UserRoleManager, Role, PermissionEffect};
    
    struct MockAuthorizer;
    
    impl Authorization for MockAuthorizer {
        fn authorize(&self, _user_id: &str, _permission: &Permission) -> Result<bool, AuthorizationError> {
            Ok(true)
        }
        
        fn has_role(&self, _user_id: &str, _role: &str) -> Result<bool, AuthorizationError> {
            Ok(false)
        }
        
        fn get_user_roles(&self, _user_id: &str) -> Result<Vec<String>, AuthorizationError> {
            Ok(Vec::new())
        }
        
        fn get_user_permissions(&self, _user_id: &str) -> Result<Vec<Permission>, AuthorizationError> {
            Ok(Vec::new())
        }
        
        fn evaluate_policy(&self, _user_id: &str, _resource: &str, _action: &str) -> Result<crate::authz::PolicyDecision, AuthorizationError> {
            Ok(crate::authz::PolicyDecision::Allow)
        }
        
        fn clone_box(&self) -> Box<dyn Authorization> {
            Box::new(self.clone())
        }
    }
    
    impl Clone for MockAuthorizer {
        fn clone(&self) -> Self {
            Self
        }
    }
    
    #[test]
    fn test_graphql_authorization() {
        let authorizer = Arc::new(MockAuthorizer);
        let graphql_auth = GraphQLAuthorization::new(authorizer);
        
        assert!(graphql_auth.can_access_field("user1", "Task", "id").unwrap());
        assert!(graphql_auth.can_execute_operation("user1", "query").unwrap());
        assert!(graphql_auth.can_access_type("user1", "Task").unwrap());
    }
    
    #[test]
    fn test_filter_fields() {
        let authorizer = Arc::new(MockAuthorizer);
        let graphql_auth = GraphQLAuthorization::new(authorizer);
        
        let fields = vec![
            "id".to_string(),
            "title".to_string(),
            "description".to_string(),
        ];
        
        let filtered = graphql_auth.filter_fields("user1", "Task", &fields).unwrap();
        
        // Mock authorizer allows all, so all fields should be returned
        assert_eq!(filtered.len(), 3);
    }
    
    #[test]
    fn test_authorization_directive() {
        let directive = AuthorizationDirective::new("tasks:read".to_string());
        
        assert_eq!(directive.required_permission(), "tasks:read");
    }
    
    #[test]
    fn test_authorization_directive_check() {
        let directive = AuthorizationDirective::new("tasks:read".to_string());
        let authorizer: Arc<dyn Authorization> = Arc::new(MockAuthorizer);
        
        assert!(directive.check_permission(&authorizer, "user1").unwrap());
    }
    
    #[test]
    fn test_authorization_directive_invalid_format() {
        let directive = AuthorizationDirective::new("invalid".to_string());
        let authorizer: Arc<dyn Authorization> = Arc::new(MockAuthorizer);
        
        assert!(directive.check_permission(&authorizer, "user1").is_err());
    }
}
