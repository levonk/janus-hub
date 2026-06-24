use super::{AuthConfig, AuthContext, AuthCredentials, AuthError, AuthResult, AuthUser, Authentication};
use async_trait::async_trait;
use oauth2::{AuthorizationCode, ClientId, ClientSecret, CsrfToken, Scope, TokenResponse};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// OAuth2 user information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuth2UserInfo {
    pub id: String,
    pub email: String,
    pub name: String,
    pub picture: Option<String>,
    pub provider: String,
}

/// OAuth2 authentication
pub struct OAuth2Auth {
    config: AuthConfig,
    clients: Arc<RwLock<HashMap<String, oauth2::basic::BasicClient>>>,
}

impl OAuth2Auth {
    pub fn new(config: AuthConfig) -> Result<Self, AuthError> {
        let oauth2_config = config.oauth2.as_ref().ok_or_else(|| {
            AuthError::ConfigurationError("OAuth2 configuration not provided".to_string())
        })?;

        let mut clients = HashMap::new();

        for (provider_name, provider_config) in &oauth2_config.providers {
            let auth_url = oauth2::AuthUrl::new(provider_config.auth_url.clone()).map_err(|e| {
                AuthError::ConfigurationError(format!("Invalid auth URL for {}: {}", provider_name, e))
            })?;
            let token_url = oauth2::TokenUrl::new(provider_config.token_url.clone()).map_err(|e| {
                AuthError::ConfigurationError(format!("Invalid token URL for {}: {}", provider_name, e))
            })?;
            let redirect_url = oauth2::RedirectUrl::new(provider_config.user_info_url.clone()).map_err(|e| {
                AuthError::ConfigurationError(format!("Invalid redirect URL for {}: {}", provider_name, e))
            })?;

            let client = oauth2::basic::BasicClient::new(
                ClientId::new(provider_config.client_id.clone()),
                Some(ClientSecret::new(provider_config.client_secret.clone())),
                auth_url,
                Some(token_url),
            )
            .set_redirect_uri(redirect_url);

            clients.insert(provider_name.clone(), client);
        }

        Ok(Self {
            config,
            clients: Arc::new(RwLock::new(clients)),
        })
    }

    pub async fn get_authorization_url(
        &self,
        provider: &str,
        _redirect_uri: &str,
    ) -> Result<(String, String), AuthError> {
        let clients = self.clients.read().await;
        let client = clients.get(provider).ok_or_else(|| {
            AuthError::ConfigurationError(format!("OAuth2 provider not found: {}", provider))
        })?;

        let (auth_url, csrf_token) = client
            .authorize_url(CsrfToken::new_random)
            .add_scope(Scope::new("email".to_string()))
            .add_scope(Scope::new("profile".to_string()))
            .url();

        Ok((auth_url.to_string(), csrf_token.secret().clone()))
    }

    pub async fn exchange_code_for_token(
        &self,
        provider: &str,
        code: &str,
        _redirect_uri: &str,
    ) -> Result<String, AuthError> {
        let clients = self.clients.read().await;
        let client = clients.get(provider).ok_or_else(|| {
            AuthError::ConfigurationError(format!("OAuth2 provider not found: {}", provider))
        })?;

        let token = client
            .exchange_code(AuthorizationCode::new(code.to_string()))
            .request_async(oauth2::reqwest::async_http_client)
            .await
            .map_err(|e| AuthError::TokenError(format!("Failed to exchange code: {}", e)))?;

        Ok(token.access_token().secret().clone())
    }
}

#[async_trait]
impl Authentication for OAuth2Auth {
    fn name(&self) -> &str {
        "oauth2"
    }

    async fn authenticate(
        &self,
        credentials: AuthCredentials,
        _context: &AuthContext,
    ) -> Result<AuthResult, AuthError> {
        match credentials {
            AuthCredentials::OAuth2 { code: _, redirect_uri: _ } => {
                // OAuth2 authentication requires a provider name, which we'll need to add to credentials
                // For now, we'll return an error
                Err(AuthError::InvalidCredentials(
                    "OAuth2 authentication requires provider name".to_string(),
                ))
            }
            _ => Err(AuthError::InvalidCredentials(
                "OAuth2 authentication requires OAuth2 credentials".to_string(),
            )),
        }
    }

    async fn validate_token(&self, _token: &str, _context: &AuthContext) -> Result<AuthUser, AuthError> {
        // OAuth2 tokens are typically validated by the provider
        // For now, we'll return a placeholder implementation
        Err(AuthError::TokenError("Token validation not yet implemented for OAuth2".to_string()))
    }

    async fn refresh_token(&self, _token: &str, _context: &AuthContext) -> Result<AuthResult, AuthError> {
        // OAuth2 token refresh
        Err(AuthError::TokenError("Token refresh not yet implemented for OAuth2".to_string()))
    }

    async fn revoke_token(&self, _token: &str, _context: &AuthContext) -> Result<(), AuthError> {
        // OAuth2 token revocation
        Ok(())
    }

    fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    fn config(&self) -> &AuthConfig {
        &self.config
    }

    fn clone_box(&self) -> Box<dyn Authentication> {
        Box::new(OAuth2Auth::new(self.config.clone()).unwrap())
    }
}
