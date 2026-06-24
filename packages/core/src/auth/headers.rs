use super::{AuthConfig, AuthContext, AuthCredentials, AuthError, AuthResult, AuthUser, Authentication};
use async_trait::async_trait;
use std::collections::HashMap;

/// X-header authentication (service-to-service authentication)
pub struct HeaderAuth {
    config: AuthConfig,
    header_configs: HashMap<String, super::HeaderConfig>,
}

impl HeaderAuth {
    pub fn new(config: AuthConfig) -> Result<Self, AuthError> {
        let header_config = config.headers.as_ref().ok_or_else(|| {
            AuthError::ConfigurationError("Header authentication configuration not provided".to_string())
        })?;

        let mut header_configs = HashMap::new();
        for (name, header_config) in &header_config.headers {
            header_configs.insert(name.clone(), header_config.clone());
        }

        Ok(Self {
            config,
            header_configs,
        })
    }

    pub fn validate_headers(&self, headers: &HashMap<String, String>) -> Result<AuthUser, AuthError> {
        for (_name, header_config) in &self.header_configs {
            if let Some(value) = headers.get(&header_config.header_name) {
                if value == &header_config.header_value {
                    return Ok(AuthUser {
                        user_id: header_config.user_id.clone(),
                        username: header_config.user_id.clone(),
                        email: None,
                        roles: header_config.roles.clone(),
                        permissions: vec!["service".to_string()],
                        metadata: HashMap::new(),
                    });
                }
            }
        }

        Err(AuthError::AuthenticationFailed(
            "No valid header configuration found".to_string(),
        ))
    }
}

#[async_trait]
impl Authentication for HeaderAuth {
    fn name(&self) -> &str {
        "headers"
    }

    async fn authenticate(
        &self,
        credentials: AuthCredentials,
        _context: &AuthContext,
    ) -> Result<AuthResult, AuthError> {
        match credentials {
            AuthCredentials::Header { headers } => {
                let user = self.validate_headers(&headers)?;
                Ok(AuthResult {
                    user,
                    token: None,
                    expires_at: None,
                })
            }
            _ => Err(AuthError::InvalidCredentials(
                "Header authentication requires header credentials".to_string(),
            )),
        }
    }

    async fn validate_token(&self, _token: &str, _context: &AuthContext) -> Result<AuthUser, AuthError> {
        Err(AuthError::TokenError("Token validation not supported for header authentication".to_string()))
    }

    async fn refresh_token(&self, _token: &str, _context: &AuthContext) -> Result<AuthResult, AuthError> {
        Err(AuthError::TokenError("Token refresh not supported for header authentication".to_string()))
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
        Box::new(HeaderAuth::new(self.config.clone()).unwrap())
    }
}
