#[cfg(test)]
mod tests {
    use super::*;
    use crate::authz::{
        Authorization, AuthorizationError, Permission, PermissionEffect, PermissionSet,
        PolicyDecision, PolicyEngine, PolicyEffect, PolicyRule, RbacAuthorizer, Role,
        RoleStore, UserRoleManager, RuleConditions,
    };
    use crate::authz::PermissionCache;
    use crate::authz::AuthorizationConfig;
    use crate::authz::policy::TimeConstraints;

    #[test]
    fn test_authorization_trait() {
        struct TestAuthorizer;
        
        impl Authorization for TestAuthorizer {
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
            
            fn evaluate_policy(&self, _user_id: &str, _resource: &str, _action: &str) -> Result<PolicyDecision, AuthorizationError> {
                Ok(PolicyDecision::Allow)
            }
            
            fn clone_box(&self) -> Box<dyn Authorization> {
                Box::new(self.clone())
            }
        }
        
        impl Clone for TestAuthorizer {
            fn clone(&self) -> Self {
                Self
            }
        }
        
        let authorizer = TestAuthorizer;
        let perm = Permission::allow("tasks".to_string(), "read".to_string());
        assert!(authorizer.authorize("user1", &perm).unwrap());
    }

    #[test]
    fn test_permission_wildcard_matching() {
        let perm = Permission::allow("*".to_string(), "read".to_string());
        assert!(perm.matches_wildcard("tasks", "read"));
        assert!(perm.matches_wildcard("resources", "read"));
        assert!(!perm.matches_wildcard("tasks", "write"));
    }

    #[test]
    fn test_permission_set_deny_override() {
        let mut set = PermissionSet::new();
        set.add(Permission::allow("tasks".to_string(), "read".to_string()));
        set.add(Permission::deny("tasks".to_string(), "read".to_string()));
        assert!(!set.is_granted("tasks", "read"));
    }

    #[test]
    fn test_role_hierarchy() {
        let mut store = RoleStore::new();
        
        let parent = Role::new("parent".to_string(), "Parent".to_string(), "Parent role".to_string());
        let mut child = Role::new("child".to_string(), "Child".to_string(), "Child role".to_string());
        child.add_permission(Permission::allow("tasks".to_string(), "write".to_string()));
        child.parent = Some("parent".to_string());
        
        store.add(parent);
        store.add(child);
        
        let child_role = store.get("child").unwrap();
        let effective = child_role.effective_permissions(&store);
        
        assert!(effective.is_granted("tasks", "write"));
    }

    #[test]
    fn test_rbac_authorization() {
        let mut role_store = RoleStore::new();
        let mut user_role_manager = UserRoleManager::new();
        
        let mut admin_role = Role::new("admin".to_string(), "Admin".to_string(), "Admin role".to_string());
        admin_role.add_permission(Permission::allow("tasks".to_string(), "read".to_string()));
        admin_role.add_permission(Permission::allow("tasks".to_string(), "write".to_string()));
        
        let mut user_role = Role::new("user".to_string(), "User".to_string(), "User role".to_string());
        user_role.add_permission(Permission::allow("tasks".to_string(), "read".to_string()));
        
        role_store.add(admin_role);
        role_store.add(user_role);
        
        user_role_manager.assign("user1".to_string(), "admin".to_string());
        user_role_manager.assign("user2".to_string(), "user".to_string());
        
        let authorizer = RbacAuthorizer::new(role_store, user_role_manager);
        
        let read_perm = Permission::allow("tasks".to_string(), "read".to_string());
        let write_perm = Permission::allow("tasks".to_string(), "write".to_string());
        
        assert!(authorizer.authorize("user1", &read_perm).unwrap());
        assert!(authorizer.authorize("user1", &write_perm).unwrap());
        assert!(authorizer.authorize("user2", &read_perm).unwrap());
        assert!(!authorizer.authorize("user2", &write_perm).unwrap());
    }

    #[test]
    fn test_policy_engine_deny_precedence() {
        let mut engine = PolicyEngine::new();
        
        let allow_policy = crate::authz::Policy {
            id: "allow".to_string(),
            name: "Allow".to_string(),
            description: "Allow policy".to_string(),
            rules: vec![
                PolicyRule {
                    id: "rule1".to_string(),
                    resource: "tasks".to_string(),
                    action: "delete".to_string(),
                    conditions: None,
                    effect: None,
                },
            ],
            effect: PolicyEffect::Allow,
            enabled: true,
        };
        
        let deny_policy = crate::authz::Policy {
            id: "deny".to_string(),
            name: "Deny".to_string(),
            description: "Deny policy".to_string(),
            rules: vec![
                PolicyRule {
                    id: "rule1".to_string(),
                    resource: "tasks".to_string(),
                    action: "delete".to_string(),
                    conditions: None,
                    effect: None,
                },
            ],
            effect: PolicyEffect::Deny,
            enabled: true,
        };
        
        engine.add_policy(allow_policy);
        engine.add_policy(deny_policy);
        
        let decision = engine
            .evaluate("user1", &["admin".to_string()], "tasks", "delete")
            .unwrap();
        
        // Deny should take precedence
        assert_eq!(decision, PolicyDecision::Deny);
    }

    #[test]
    fn test_policy_time_constraints() {
        let mut engine = PolicyEngine::new();
        
        let policy = crate::authz::Policy {
            id: "time-policy".to_string(),
            name: "Time Policy".to_string(),
            description: "Time-based policy".to_string(),
            rules: vec![
                PolicyRule {
                    id: "rule1".to_string(),
                    resource: "tasks".to_string(),
                    action: "read".to_string(),
                    conditions: Some(RuleConditions {
                        users: None,
                        roles: None,
                        time: Some(TimeConstraints {
                            allowed_windows: Some(vec!["09:00-17:00".to_string()]),
                            excluded_windows: None,
                        }),
                        attributes: None,
                    }),
                    effect: None,
                },
            ],
            effect: PolicyEffect::Allow,
            enabled: true,
        };
        
        engine.add_policy(policy);
        
        // Policy should be applicable (time constraints not yet implemented in evaluation)
        let decision = engine
            .evaluate("user1", &["admin".to_string()], "tasks", "read")
            .unwrap();
        
        assert_eq!(decision, PolicyDecision::Allow);
    }

    #[test]
    fn test_cache_expiration() {
        let mut cache = PermissionCache::new(std::time::Duration::from_millis(100));
        
        let mut permissions = PermissionSet::new();
        permissions.add(Permission::allow("tasks".to_string(), "read".to_string()));
        
        cache.set("user1".to_string(), permissions);
        
        assert!(cache.get("user1").is_some());
        
        std::thread::sleep(std::time::Duration::from_millis(150));
        
        assert!(cache.get("user1").is_none());
    }

    #[test]
    fn test_cache_invalidation() {
        let mut cache = PermissionCache::with_default_ttl();
        
        let permissions = PermissionSet::new();
        cache.set("user1".to_string(), permissions);
        
        cache.invalidate("user1");
        
        assert!(cache.get("user1").is_none());
    }

    #[test]
    fn test_authorization_error_user_not_found() {
        let error = AuthorizationError::UserNotFound("user1".to_string());
        assert!(error.to_string().contains("user1"));
    }

    #[test]
    fn test_authorization_error_unauthorized() {
        let error = AuthorizationError::Unauthorized;
        assert!(error.to_string().contains("Unauthorized"));
    }

    #[test]
    fn test_policy_decision_equality() {
        assert_eq!(PolicyDecision::Allow, PolicyDecision::Allow);
        assert_ne!(PolicyDecision::Allow, PolicyDecision::Deny);
    }

    #[test]
    fn test_permission_effect_serialization() {
        let effect = PermissionEffect::Allow;
        let json = serde_json::to_string(&effect).unwrap();
        assert!(json.contains("allow"));
    }

    #[test]
    fn test_role_system_flag() {
        let system_role = Role::system("system".to_string(), "System".to_string(), "System role".to_string());
        assert!(system_role.is_system);
        
        let regular_role = Role::new("user".to_string(), "User".to_string(), "User role".to_string());
        assert!(!regular_role.is_system);
    }

    #[test]
    fn test_user_role_manager_multiple_roles() {
        let mut manager = UserRoleManager::new();
        
        manager.assign("user1".to_string(), "admin".to_string());
        manager.assign("user1".to_string(), "user".to_string());
        manager.assign("user1".to_string(), "operator".to_string());
        
        let roles = manager.get_user_roles("user1");
        assert_eq!(roles.len(), 3);
    }

    #[test]
    fn test_permission_conditions() {
        let conditions = crate::authz::permission::PermissionConditions {
            time_constraints: Some(crate::authz::permission::TimeConstraints {
                allowed_windows: Some(vec!["09:00-17:00".to_string()]),
                excluded_windows: None,
            }),
            attribute_constraints: None,
        };
        
        let mut perm = Permission::allow("tasks".to_string(), "read".to_string());
        perm.conditions = Some(conditions);
        
        assert!(perm.conditions.is_some());
    }

    #[test]
    fn test_authorization_config_validation() {
        let mut config = AuthorizationConfig::default();
        
        let role1 = Role::new("admin".to_string(), "Admin".to_string(), "Admin role".to_string());
        let role2 = Role::new("admin".to_string(), "Admin2".to_string(), "Admin2 role".to_string());
        
        config.roles.push(role1);
        config.roles.push(role2);
        
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_authorization_config_yaml_roundtrip() {
        let config = AuthorizationConfig::default();
        
        let yaml = config.to_yaml().unwrap();
        let parsed = AuthorizationConfig::from_yaml(&yaml).unwrap();
        
        assert_eq!(parsed.roles.len(), 0);
        assert_eq!(parsed.policies.len(), 0);
    }
}
