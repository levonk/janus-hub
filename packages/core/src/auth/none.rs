use super::{AuthConfig, AuthContext, AuthCredentials, AuthError, AuthResult, AuthUser, Authentication};
use async_trait::async_trait;
use std::collections::HashMap;

/// None authentication - allows unauthenticated access
pub struct NoneAuth {
    config: AuthConfig,
}

impl NoneAuth {
    pub fn new(config: AuthConfig) -> Self {
        Self { config }
    }
}

#[async_trait]
impl Authentication for NoneAuth {
    fn name(&self) -> &str {
        "none"
    }

    async fn authenticate(
        &self,
        _credentials: AuthCredentials,
        _context: &AuthContext,
    ) -> Result<AuthResult, AuthError> {
        // Return a default anonymous user
        let user = AuthUser {
            user_id: "anonymous".to_string(),
            username: "anonymous".to_string(),
            email: None,
            roles: vec!["anonymous".to_string()],
            permissions: vec!["read".to_string()],
            metadata: HashMap::new(),
        };

        Ok(AuthResult {
            user,
            token: None,
            expires_at: None,
        })
    }

    async fn validate_token(&self, _token: &str, _context: &AuthContext) -> Result<AuthUser, AuthError> {
        // Always validate as anonymous user
        Ok(AuthUser {
            user_id: "anonymous".to_string(),
            username: "anonymous".to_string(),
            email: None,
            roles: vec!["anonymous".to_string()],
            permissions: vec!["read".to_string()],
            metadata: HashMap::new(),
        })
    }

    async fn refresh_token(&self, _token: &str, _context: &AuthContext) -> Result<AuthResult, AuthError> {
        Err(AuthError::TokenError("Token refresh not supported for none authentication".to_string()))
    }

    async fn revoke_token(&self, _token: &str, _context: &AuthContext) -> Result<(), AuthError> {
        Ok(())
    }

    fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    fn config(&self) -> &AuthConfig {
        &self.config
    }

    fn clone_box(&self) -> Box<dyn Authentication> {
        Box::new(NoneAuth::new(self.config.clone()))
    }
}
