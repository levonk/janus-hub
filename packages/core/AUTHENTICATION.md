# Authentication System

The Janus-Hub authentication system provides a pluggable, multi-method authentication framework supporting various authentication strategies.

## Overview

The authentication system is built around a core `Authentication` trait that defines the interface for all authentication methods. This allows for easy extension and customization of authentication strategies.

## Supported Authentication Methods

### 1. None Authentication
- **Purpose**: Allows unauthenticated access (useful for development or public endpoints)
- **Configuration**: Set `method: none` in `config/auth.yaml`
- **User**: Returns an anonymous user with read-only permissions

### 2. YAML Authentication (Local)
- **Purpose**: Local user authentication using a YAML file
- **Configuration**: Set `method: local` and provide `yaml.users_file` path
- **User Database**: `config/users.yaml` contains user definitions with bcrypt-hashed passwords
- **Password Hashing**: Uses bcrypt with default work factor (10)

### 3. JWT Authentication
- **Purpose**: Token-based authentication with signed JWT tokens
- **Configuration**: Set `method: jwt` and provide JWT configuration
- **Algorithms**: Supports HS256 (development) and RS256 (production)
- **Token Features**: 
  - Configurable expiration (default: 24 hours)
  - Token refresh support (default: 7 days)
  - Issuer and audience validation

### 4. OAuth2/OIDC Authentication
- **Purpose**: External authentication via OAuth2 providers
- **Configuration**: Set `method: oauth2` and configure providers
- **Supported Providers**: Google, GitHub, and any OAuth2-compliant provider
- **Features**: 
  - Authorization URL generation
  - Code-to-token exchange
  - User info retrieval

### 5. Web-Based Authentication
- **Purpose**: Web UI authentication with session management
- **Configuration**: Set `method: web`
- **Features**: 
  - Login/logout URL generation
  - Session token validation
  - OAuth2 callback handling

### 6. X-Header Authentication
- **Purpose**: Service-to-service authentication via HTTP headers
- **Configuration**: Set `method: headers` and configure header mappings
- **Use Case**: Internal service authentication
- **Features**: Custom header validation with role assignment

### 7. API Key Authentication
- **Purpose**: API key-based authentication for programmatic access
- **Configuration**: Set `method: api_key` and configure API keys
- **Features**: 
  - Key-based authentication
  - Configurable scopes/permissions
  - Optional expiration dates

## Configuration

### Main Configuration (`config/auth.yaml`)

```yaml
enabled: true
method: local  # Options: none, local, jwt, oauth2, web, headers, api_key

# JWT configuration (for jwt method)
jwt:
  secret: "your-secret-key-change-in-production"
  algorithm: hs256  # Options: hs256, rs256
  expiration_hours: 24
  refresh_expiration_hours: 168  # 7 days
  issuer: "janus-hub"
  audience: "janus-hub-users"

# OAuth2 configuration (for oauth2 method)
oauth2:
  providers:
    google:
      client_id: "your-google-client-id"
      client_secret: "your-google-client-secret"
      auth_url: "https://accounts.google.com/o/oauth2/auth"
      token_url: "https://oauth2.googleapis.com/token"
      user_info_url: "https://www.googleapis.com/oauth2/v2/userinfo"
      scopes:
        - "email"
        - "profile"

# API key configuration (for api_key method)
api_keys:
  keys:
    admin-key:
      key: "sk-admin-1234567890abcdef"
      user_id: "admin"
      scopes:
        - "read"
        - "write"
        - "admin"
      expires_at: null  # null means no expiration

# Header authentication configuration (for headers method)
headers:
  headers:
    internal-service:
      header_name: "X-Internal-Service"
      header_value: "internal-secret-key"
      user_id: "internal-service"
      roles:
        - "service"
        - "internal"

# YAML authentication configuration (for local method)
yaml:
  users_file: "config/users.yaml"

# Session configuration
session:
  timeout_minutes: 60
  max_sessions_per_user: 5
  cleanup_interval_minutes: 30
```

### User Database (`config/users.yaml`)

```yaml
admin:
  user_id: "admin"
  username: "admin"
  email: "admin@janus-hub.local"
  password_hash: "$2b$10$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy"  # "password"
  roles:
    - "admin"
    - "user"
  permissions:
    - "read"
    - "write"
    - "delete"
    - "admin"
  metadata:
    department: "IT"
    location: "HQ"
```

## Usage

### Basic Authentication

```rust
use janus_hub_core::{AuthConfig, AuthContext, AuthCredentials, AuthPluginRegistry};

// Load configuration
let config = AuthConfig::from_file("config/auth.yaml")?;

// Create authentication registry
let registry = AuthPluginRegistry::new(config);
registry.register_all().await?;

// Get active authentication method
let auth = registry.get_active_plugin().await?;

// Authenticate user
let context = AuthContext::default();
let credentials = AuthCredentials::Basic {
    username: "admin".to_string(),
    password: "password".to_string(),
};

let result = auth.authenticate(credentials, &context).await?;
println!("Authenticated user: {}", result.user.username);
```

### Session Management

```rust
use janus_hub_core::{SessionManager, AuthUser};

let session_manager = SessionManager::new(config);

// Create a session
let session = session_manager.create_session(&user).await?;

// Validate a session
let session = session_manager.get_session(&session_id).await?;

// Revoke a session
session_manager.revoke_session(&session_id).await?;

// Cleanup expired sessions
let cleaned = session_manager.cleanup_expired_sessions().await?;
```

### Axum Middleware Integration

```rust
use janus_hub_core::auth::{AuthState, auth_middleware, require_auth};

// Create authentication state
let auth_state = AuthState {
    registry: Arc::new(registry),
};

// Add authentication middleware to router
let app = Router::new()
    .route("/protected", get(protected_handler))
    .layer(auth_middleware)
    .with_state(auth_state);

// In handler
async fn protected_handler(
    Extension(user): Extension<AuthUser>,
) -> Result<String, StatusCode> {
    Ok(format!("Hello, {}!", user.username))
}
```

## Security Best Practices

1. **Password Hashing**: Always use bcrypt with appropriate work factor (default: 10)
2. **JWT Secrets**: Use strong, randomly generated secrets for JWT signing
3. **Token Expiration**: Set appropriate token lifetimes (shorter for sensitive operations)
4. **HTTPS**: Always use HTTPS in production to prevent token interception
5. **API Keys**: Rotate API keys regularly and use environment variables for secrets
6. **Session Management**: Implement session cleanup and timeout policies
7. **Rate Limiting**: Implement rate limiting on authentication endpoints
8. **Audit Logging**: Log all authentication attempts for security monitoring

## Testing

Run authentication tests:

```bash
cargo test --package janus-hub-core --lib auth
```

## Extending Authentication

To add a new authentication method:

1. Implement the `Authentication` trait
2. Add configuration to `AuthConfig`
3. Register the method in `AuthPluginRegistry`
4. Add unit tests in `auth/tests.rs`

Example:

```rust
use async_trait::async_trait;
use janus_hub_core::auth::{Authentication, AuthConfig, AuthContext, AuthCredentials, AuthError, AuthResult, AuthUser};

pub struct CustomAuth {
    config: AuthConfig,
}

#[async_trait]
impl Authentication for CustomAuth {
    fn name(&self) -> &str {
        "custom"
    }

    async fn authenticate(
        &self,
        credentials: AuthCredentials,
        context: &AuthContext,
    ) -> Result<AuthResult, AuthError> {
        // Implement custom authentication logic
        todo!()
    }

    // Implement other required methods...
}
```

## API Reference

### Authentication Trait

```rust
#[async_trait]
pub trait Authentication: Send + Sync {
    fn name(&self) -> &str;
    async fn authenticate(&self, credentials: AuthCredentials, context: &AuthContext) -> Result<AuthResult, AuthError>;
    async fn validate_token(&self, token: &str, context: &AuthContext) -> Result<AuthUser, AuthError>;
    async fn refresh_token(&self, token: &str, context: &AuthContext) -> Result<AuthResult, AuthError>;
    async fn revoke_token(&self, token: &str, context: &AuthContext) -> Result<(), AuthError>;
    fn is_enabled(&self) -> bool;
    fn config(&self) -> &AuthConfig;
    fn clone_box(&self) -> Box<dyn Authentication>;
}
```

### AuthUser

```rust
pub struct AuthUser {
    pub user_id: String,
    pub username: String,
    pub email: Option<String>,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub metadata: HashMap<String, String>,
}
```

### AuthCredentials

```rust
pub enum AuthCredentials {
    None,
    Basic { username: String, password: String },
    Bearer { token: String },
    ApiKey { key: String },
    Header { headers: HashMap<String, String> },
    OAuth2 { code: String, redirect_uri: String },
}
```

## Troubleshooting

### Common Issues

1. **YAML Authentication Fails**: Ensure `config/users.yaml` exists and contains valid bcrypt hashes
2. **JWT Validation Fails**: Check that the secret matches between token generation and validation
3. **OAuth2 Redirect Issues**: Verify redirect URIs match between provider configuration and OAuth2 app settings
4. **Header Authentication Not Working**: Ensure headers are being sent correctly and match configuration
5. **Session Expiration**: Check session timeout configuration and cleanup interval

### Debug Mode

Enable debug logging for authentication:

```rust
tracing_subscriber::fmt()
    .with_max_level(tracing::Level::DEBUG)
    .init();
```

## Future Enhancements

- Multi-factor authentication (MFA)
- Biometric authentication support
- Token blacklisting for immediate revocation
- Advanced session management (device tracking, concurrent session limits)
- Authentication event streaming and webhooks
- Enhanced OAuth2 provider support
- SAML integration
- LDAP/Active Directory integration
