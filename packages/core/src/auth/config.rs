use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Authentication configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub enabled: bool,
    pub method: AuthMethod,
    pub jwt: Option<JwtConfig>,
    pub oauth2: Option<OAuth2Config>,
    pub api_keys: Option<ApiKeyConfig>,
    pub headers: Option<HeaderAuthConfig>,
    pub yaml: Option<YamlAuthConfig>,
    pub session: Option<SessionConfig>,
}

/// Authentication method
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuthMethod {
    None,
    Local,
    Jwt,
    OAuth2,
    Web,
    Headers,
    ApiKey,
}

impl Default for AuthMethod {
    fn default() -> Self {
        AuthMethod::None
    }
}

/// JWT configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtConfig {
    pub secret: String,
    pub algorithm: JwtAlgorithm,
    pub expiration_hours: i64,
    pub refresh_expiration_hours: i64,
    pub issuer: String,
    pub audience: String,
}

/// JWT algorithm
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JwtAlgorithm {
    HS256,
    RS256,
}

impl Default for JwtAlgorithm {
    fn default() -> Self {
        JwtAlgorithm::HS256
    }
}

/// OAuth2 configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuth2Config {
    pub providers: HashMap<String, OAuth2Provider>,
}

/// OAuth2 provider configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuth2Provider {
    pub client_id: String,
    pub client_secret: String,
    pub auth_url: String,
    pub token_url: String,
    pub user_info_url: String,
    pub scopes: Vec<String>,
}

/// API key configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyConfig {
    pub keys: HashMap<String, ApiKey>,
}

/// API key definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    pub key: String,
    pub user_id: String,
    pub scopes: Vec<String>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Header authentication configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderAuthConfig {
    pub headers: HashMap<String, HeaderConfig>,
}

/// Header configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderConfig {
    pub header_name: String,
    pub header_value: String,
    pub user_id: String,
    pub roles: Vec<String>,
}

/// YAML authentication configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlAuthConfig {
    pub users_file: String,
}

/// Session configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub timeout_minutes: i64,
    pub max_sessions_per_user: usize,
    pub cleanup_interval_minutes: i64,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            method: AuthMethod::None,
            jwt: None,
            oauth2: None,
            api_keys: None,
            headers: None,
            yaml: None,
            session: None,
        }
    }
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            timeout_minutes: 60,
            max_sessions_per_user: 5,
            cleanup_interval_minutes: 30,
        }
    }
}
