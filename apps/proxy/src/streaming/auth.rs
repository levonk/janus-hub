use crate::streaming::error::StreamingError;
use axum::{
    extract::Request,
    http::HeaderMap,
    middleware::Next,
    response::Response,
};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub require_auth: bool,
    pub allowed_tokens: Vec<String>,
    pub api_key_header: String,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            require_auth: false,
            allowed_tokens: Vec::new(),
            api_key_header: "x-api-key".to_string(),
        }
    }
}

pub struct StreamingAuth {
    config: Arc<AuthConfig>,
}

impl StreamingAuth {
    pub fn new(config: AuthConfig) -> Self {
        Self {
            config: Arc::new(config),
        }
    }

    pub fn with_default_config() -> Self {
        Self::new(AuthConfig::default())
    }

    pub fn validate_request(&self, headers: &HeaderMap) -> Result<(), StreamingError> {
        if !self.config.require_auth {
            return Ok(());
        }

        let api_key = headers
            .get(&self.config.api_key_header)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| StreamingError::AuthenticationRequired)?;

        if self.config.allowed_tokens.contains(&api_key.to_string()) {
            Ok(())
        } else {
            Err(StreamingError::AuthorizationFailed("Invalid API key".to_string()))
        }
    }

    pub fn add_token(&mut self, token: String) {
        if let Some(config) = Arc::get_mut(&mut self.config) {
            config.allowed_tokens.push(token);
        }
    }

    pub fn remove_token(&mut self, token: &str) {
        if let Some(config) = Arc::get_mut(&mut self.config) {
            config.allowed_tokens.retain(|t| t != token);
        }
    }
}

impl Default for StreamingAuth {
    fn default() -> Self {
        Self::with_default_config()
    }
}

pub async fn auth_middleware(
    auth: axum::extract::State<Arc<StreamingAuth>>,
    request: Request,
    next: Next,
) -> Result<Response, StreamingError> {
    auth.validate_request(request.headers())?;
    Ok(next.run(request).await)
}