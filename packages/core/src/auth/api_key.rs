use super::{AuthConfig, AuthContext, AuthCredentials, AuthError, AuthResult, AuthUser, Authentication};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// API key authentication
pub struct ApiKeyAuth {
    config: AuthConfig,
    api_keys: Arc<RwLock<HashMap<String, super::ApiKey>>>,
}

impl ApiKeyAuth {
    pub fn new(config: AuthConfig) -> Result<Self, AuthError> {
        let api_key_config = config.api_keys.as_ref().ok_or_else(|| {
            AuthError::ConfigurationError("API key configuration not provided".to_string())
        })?;

        let mut api_keys = HashMap::new();
        for (_name, api_key) in &api_key_config.keys {
            api_keys.insert(api_key.key.clone(), api_key.clone());
        }

        Ok(Self {
            config,
            api_keys: Arc::new(RwLock::new(api_keys)),
        })
    }

    pub async fn add_api_key(&self, api_key: super::ApiKey) -> Result<(), AuthError> {
        let mut api_keys = self.api_keys.write().await;
        api_keys.insert(api_key.key.clone(), api_key);
        Ok(())
    }

    pub async fn remove_api_key(&self, key: &str) -> Result<(), AuthError> {
        let mut api_keys = self.api_keys.write().await;
        api_keys.remove(key);
        Ok(())
    }

    pub async fn validate_api_key(&self, key: &str) -> Result<AuthUser, AuthError> {
        let api_keys = self.api_keys.read().await;
        let api_key = api_keys.get(key).ok_or_else(|| {
            AuthError::AuthenticationFailed("Invalid API key".to_string())
        })?;

        // Check if the API key has expired
        if let Some(expires_at) = api_key.expires_at {
            if chrono::Utc::now() > expires_at {
                return Err(AuthError::AuthenticationFailed("API key has expired".to_string()));
            }
        }

        Ok(AuthUser {
            user_id: api_key.user_id.clone(),
            username: api_key.user_id.clone(),
            email: None,
            roles: vec!["api".to_string()],
            permissions: api_key.scopes.clone(),
            metadata: HashMap::new(),
        })
    }
}

#[async_trait]
impl Authentication for ApiKeyAuth {
    fn name(&self) -> &str {
        "api_key"
    }

    async fn authenticate(
        &self,
        credentials: AuthCredentials,
        _context: &AuthContext,
    ) -> Result<AuthResult, AuthError> {
        match credentials {
            AuthCredentials::ApiKey { key } => {
                let user = self.validate_api_key(&key).await?;
                Ok(AuthResult {
                    user,
                    token: Some(key),
                    expires_at: None,
                })
            }
            _ => Err(AuthError::InvalidCredentials(
                "API key authentication requires API key credentials".to_string(),
            )),
        }
    }

    async fn validate_token(&self, token: &str, _context: &AuthContext) -> Result<AuthUser, AuthError> {
        self.validate_api_key(token).await
    }

    async fn refresh_token(&self, _token: &str, _context: &AuthContext) -> Result<AuthResult, AuthError> {
        Err(AuthError::TokenError("Token refresh not supported for API key authentication".to_string()))
    }

    async fn revoke_token(&self, token: &str, _context: &AuthContext) -> Result<(), AuthError> {
        self.remove_api_key(token).await
    }

    fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    fn config(&self) -> &AuthConfig {
        &self.config
    }

    fn clone_box(&self) -> Box<dyn Authentication> {
        Box::new(ApiKeyAuth::new(self.config.clone()).unwrap())
    }
}
