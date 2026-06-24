# Authorization Framework

The Janus-Hub authorization framework provides a comprehensive, pluggable system for managing access control with role-based access control (RBAC), policy evaluation, and custom authorization plugins.

## Overview

The authorization framework is built around the following core concepts:

- **Authorization Trait**: Core interface for pluggable authorization systems
- **RBAC**: Role-based access control with hierarchical roles and permissions
- **Policy Engine**: Flexible policy evaluation with rules and conditions
- **Permission Caching**: Performance optimization for permission checks
- **Audit Logging**: Comprehensive audit trail for authorization decisions
- **Custom Plugins**: Extensible plugin system for custom authorization logic

## Core Components

### Authorization Trait

The `Authorization` trait defines the core interface for authorization systems:

```rust
pub trait Authorization: Send + Sync {
    fn authorize(&self, user_id: &str, permission: &Permission) -> Result<bool, AuthorizationError>;
    fn has_role(&self, user_id: &str, role: &str) -> Result<bool, AuthorizationError>;
    fn get_user_roles(&self, user_id: &str) -> Result<Vec<String>, AuthorizationError>;
    fn get_user_permissions(&self, user_id: &str) -> Result<Vec<Permission>, AuthorizationError>;
    fn evaluate_policy(&self, user_id: &str, resource: &str, action: &str) -> Result<PolicyDecision, AuthorizationError>;
    fn clone_box(&self) -> Box<dyn Authorization>;
}
```

### Permission Model

Permissions are defined with a resource, action, and effect:

```rust
pub struct Permission {
    pub resource: String,
    pub action: String,
    pub effect: PermissionEffect,
    pub conditions: Option<PermissionConditions>,
}
```

**Example:**
```rust
let read_permission = Permission::allow("tasks".to_string(), "read".to_string());
let delete_permission = Permission::deny("tasks".to_string(), "delete".to_string());
```

### RBAC System

The RBAC system provides hierarchical role management:

```rust
// Create roles
let mut admin_role = Role::new("admin".to_string(), "Admin".to_string(), "Admin role".to_string());
admin_role.add_permission(Permission::allow("*".to_string(), "*".to_string()));

let mut user_role = Role::new("user".to_string(), "User".to_string(), "User role".to_string());
user_role.add_permission(Permission::allow("tasks".to_string(), "read".to_string()));

// Set up role store and user-role manager
let mut role_store = RoleStore::new();
role_store.add(admin_role);
role_store.add(user_role);

let mut user_role_manager = UserRoleManager::new();
user_role_manager.assign("user1".to_string(), "admin".to_string());

// Create authorizer
let authorizer = RbacAuthorizer::new(role_store, user_role_manager);
```

### Policy Engine

The policy engine evaluates authorization policies with rules and conditions:

```rust
let mut engine = PolicyEngine::new();

let policy = Policy {
    id: "task-policy".to_string(),
    name: "Task Policy".to_string(),
    description: "Policy for task access".to_string(),
    rules: vec![
        PolicyRule {
            id: "rule1".to_string(),
            resource: "tasks".to_string(),
            action: "read".to_string(),
            conditions: Some(RuleConditions {
                roles: Some(vec!["admin".to_string(), "user".to_string()]),
                ..Default::default()
            }),
            effect: None,
        },
    ],
    effect: PolicyEffect::Allow,
    enabled: true,
};

engine.add_policy(policy);
let decision = engine.evaluate("user1", &["admin".to_string()], "tasks", "read")?;
```

### Permission Caching

Permission caching improves performance by caching user permissions:

```rust
let mut cache = PermissionCache::with_default_ttl(); // 5-minute TTL

// Cache permissions for a user
let mut permissions = PermissionSet::new();
permissions.add(Permission::allow("tasks".to_string(), "read".to_string()));
cache.set("user1".to_string(), permissions);

// Check permissions from cache
if let Some(granted) = cache.is_granted("user1", "tasks", "read") {
    // Use cached result
}
```

### Audit Logging

Audit logging provides a comprehensive trail of authorization decisions:

```rust
// In-memory logger for testing
let logger = InMemoryAuditLogger::new();
logger.log_allow("user1", "tasks", "read");
logger.log_deny("user1", "tasks", "delete", Some("Insufficient permissions".to_string()));

// Stdout logger for development
let logger = StdoutAuditLogger::new();

// No-op logger when audit logging is disabled
let logger = NoOpAuditLogger;
```

## Configuration

Authorization is configured via YAML files:

### Authorization Configuration (`config/authorization.yaml`)

```yaml
cache:
  enabled: true
  ttl_seconds: 300

audit:
  enabled: true
  log_decisions: true
  log_failures: true

roles:
  - id: admin
    name: Administrator
    description: Full system access
    permissions:
      - resource: "*"
        action: "*"
        effect: allow
    is_system: true

  - id: user
    name: User
    description: Standard user
    permissions:
      - resource: tasks
        action: read
        effect: allow
      - resource: tasks
        action: create
        effect: allow

policies:
  - id: default-deny
    name: Default Deny
    description: Default deny policy
    effect: deny
    enabled: true
    rules:
      - id: deny-all
        resource: "*"
        action: "*"
        effect: deny
```

### Loading Configuration

```rust
let config = AuthorizationConfig::from_yaml_file("config/authorization.yaml")?;
config.validate()?;
```

## Integration

### Axum Middleware

The authorization middleware integrates with Axum HTTP routes:

```rust
use janus_hub_core::{AuthorizationState, authorization_middleware};

let state = AuthorizationState::new(Arc::new(authorizer));

let app = Router::new()
    .route("/api/tasks", get(get_tasks))
    .route_layer(middleware::from_fn_with_state(state.clone(), authorization_middleware))
    .with_state(state);
```

### GraphQL Integration

GraphQL authorization is handled via directives:

```rust
use janus_hub_core::GraphQLAuthorization;

let graphql_auth = GraphQLAuthorization::new(Arc::new(authorizer));

// Check field-level access
if graphql_auth.can_access_field("user1", "Task", "id")? {
    // Allow access
}

// Check operation access
if graphql_auth.can_execute_operation("user1", "query")? {
    // Allow query
}
```

## Custom Authorization Plugins

You can create custom authorization plugins:

```rust
use janus_hub_core::AuthorizationPlugin;

struct CustomPlugin {
    name: String,
    version: String,
}

impl AuthorizationPlugin for CustomPlugin {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn version(&self) -> &str {
        &self.version
    }
    
    fn authorize(&self, user_id: &str, permission: &Permission) -> Result<bool, AuthorizationError> {
        // Custom authorization logic
        Ok(true)
    }
    
    fn evaluate_policy(&self, user_id: &str, resource: &str, action: &str) -> Result<PolicyDecision, AuthorizationError> {
        // Custom policy evaluation
        Ok(PolicyDecision::Allow)
    }
    
    fn can_handle(&self, resource: &str) -> bool {
        resource == "custom-resource"
    }
}
```

## Security Best Practices

1. **Default Deny**: Always use a default deny policy for unknown permissions
2. **Principle of Least Privilege**: Grant only the minimum required permissions
3. **Audit Logging**: Enable audit logging for all authorization decisions
4. **Regular Review**: Periodically review and update roles and permissions
5. **Defense in Depth**: Use multiple layers of authorization checks
6. **Cache Invalidation**: Invalidate permission cache when roles/permissions change

## Testing

Run authorization tests:

```bash
cargo test --package janus-hub-core --lib authz
```

## Error Handling

Authorization errors are comprehensive:

```rust
pub enum AuthorizationError {
    UserNotFound(String),
    RoleNotFound(String),
    PermissionNotFound(String),
    PolicyEvaluationFailed(String),
    ConfigError(String),
    CacheError(String),
    DatabaseError(String),
    Unauthorized,
    Internal(String),
}
```

## Performance Considerations

- **Permission Caching**: Use caching to reduce database lookups
- **Policy Evaluation**: Keep policies simple for faster evaluation
- **Role Hierarchy**: Limit role hierarchy depth to avoid complex inheritance
- **Audit Logging**: Consider async audit logging for high-traffic systems

## Future Enhancements

- ABAC (Attribute-Based Access Control) support
- Temporal constraints for permissions
- Geolocation-based authorization
- Machine learning for anomaly detection
- Advanced policy debugging tools
