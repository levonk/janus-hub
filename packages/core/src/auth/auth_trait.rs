use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

use super::config::AuthConfig;

/// Authentication errors
#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),

    #[error("Invalid credentials: {0}")]
    InvalidCredentials(String),

    #[error("Token error: {0}")]
    TokenError(String),

    #[error("Configuration error: {0}")]
    ConfigurationError(String),

    #[error("User not found: {0}")]
    UserNotFound(String),

    #[error("Session error: {0}")]
    SessionError(String),

    #[error("Authentication method not supported")]
    MethodNotSupported,

    #[error("Permission denied: {0}")]
    PermissionDenied(String),
}

/// User information after successful authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthUser {
    pub user_id: String,
    pub username: String,
    pub email: Option<String>,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub metadata: HashMap<String, String>,
}

/// Authentication context containing request information
#[derive(Debug, Clone)]
pub struct AuthContext {
    pub request_id: String,
    pub client_ip: Option<String>,
    pub user_agent: Option<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl Default for AuthContext {
    fn default() -> Self {
        Self {
            request_id: uuid::Uuid::new_v4().to_string(),
            client_ip: None,
            user_agent: None,
            timestamp: chrono::Utc::now(),
        }
    }
}

/// Authentication credentials
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AuthCredentials {
    None,
    Basic { username: String, password: String },
    Bearer { token: String },
    ApiKey { key: String },
    Header { headers: HashMap<String, String> },
    OAuth2 { code: String, redirect_uri: String },
}

/// Authentication result
#[derive(Debug, Clone)]
pub struct AuthResult {
    pub user: AuthUser,
    pub token: Option<String>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Core authentication trait that all authentication methods must implement
#[async_trait]
pub trait Authentication: Send + Sync {
    /// Get authentication method name
    fn name(&self) -> &str;

    /// Authenticate credentials and return user information
    async fn authenticate(
        &self,
        credentials: AuthCredentials,
        context: &AuthContext,
    ) -> Result<AuthResult, AuthError>;

    /// Validate an existing token/session
    async fn validate_token(&self, token: &str, context: &AuthContext) -> Result<AuthUser, AuthError>;

    /// Refresh an existing token/session
    async fn refresh_token(&self, token: &str, context: &AuthContext) -> Result<AuthResult, AuthError>;

    /// Logout/revoke a token/session
    async fn revoke_token(&self, token: &str, context: &AuthContext) -> Result<(), AuthError>;

    /// Check if authentication method is enabled
    fn is_enabled(&self) -> bool;

    /// Get authentication method configuration
    fn config(&self) -> &AuthConfig;

    /// Clone the authentication trait object
    fn clone_box(&self) -> Box<dyn Authentication>;
}
