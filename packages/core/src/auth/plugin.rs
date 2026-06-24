use super::{
    api_key, headers, jwt, none, oauth2, web, yaml, AuthConfig, Authentication, AuthError,
};
use janus_hub_plugin_interface::{Plugin, PluginError, PluginMetadata};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use tokio::sync::RwLock;

/// Authentication plugin registry
pub struct AuthPluginRegistry {
    plugins: Arc<RwLock<HashMap<String, Box<dyn Authentication>>>>,
    config: AuthConfig,
}

impl AuthPluginRegistry {
    pub fn new(config: AuthConfig) -> Self {
        Self {
            plugins: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    pub async fn register_all(&self) -> Result<(), AuthError> {
        let mut plugins = self.plugins.write().await;

        // Register None authentication
        let none_auth = none::NoneAuth::new(self.config.clone());
        plugins.insert("none".to_string(), Box::new(none_auth));

        // Register YAML authentication if configured
        if let Some(yaml_config) = &self.config.yaml {
            let yaml_auth = yaml::YamlAuth::new(self.config.clone(), yaml_config.users_file.clone())?;
            plugins.insert("yaml".to_string(), Box::new(yaml_auth));
        }

        // Register JWT authentication if configured
        if self.config.jwt.is_some() {
            let jwt_auth = jwt::JwtAuth::new(self.config.clone())?;
            plugins.insert("jwt".to_string(), Box::new(jwt_auth));
        }

        // Register OAuth2 authentication if configured
        if self.config.oauth2.is_some() {
            let oauth2_auth = oauth2::OAuth2Auth::new(self.config.clone())?;
            plugins.insert("oauth2".to_string(), Box::new(oauth2_auth));
        }

        // Register Web authentication if configured
        if matches!(self.config.method, super::AuthMethod::Web) {
            let web_auth = web::WebAuth::new(self.config.clone());
            plugins.insert("web".to_string(), Box::new(web_auth));
        }

        // Register Header authentication if configured
        if self.config.headers.is_some() {
            let header_auth = headers::HeaderAuth::new(self.config.clone())?;
            plugins.insert("headers".to_string(), Box::new(header_auth));
        }

        // Register API key authentication if configured
        if self.config.api_keys.is_some() {
            let api_key_auth = api_key::ApiKeyAuth::new(self.config.clone())?;
            plugins.insert("api_key".to_string(), Box::new(api_key_auth));
        }

        Ok(())
    }

    pub async fn get_plugin(&self, name: &str) -> Result<Arc<dyn Authentication>, AuthError> {
        let plugins = self.plugins.read().await;
        plugins
            .get(name)
            .map(|p| {
                // Convert Box to Arc
                let boxed: Box<dyn Authentication> = p.as_ref().clone_box();
                Arc::from(boxed)
            })
            .ok_or_else(|| AuthError::MethodNotSupported)
    }

    pub async fn get_active_plugin(&self) -> Result<Arc<dyn Authentication>, AuthError> {
        let method_name = match self.config.method {
            super::AuthMethod::None => "none",
            super::AuthMethod::Local => "yaml",
            super::AuthMethod::Jwt => "jwt",
            super::AuthMethod::OAuth2 => "oauth2",
            super::AuthMethod::Web => "web",
            super::AuthMethod::Headers => "headers",
            super::AuthMethod::ApiKey => "api_key",
        };

        self.get_plugin(method_name).await
    }

    pub async fn list_plugins(&self) -> Vec<String> {
        let plugins = self.plugins.read().await;
        plugins.keys().cloned().collect()
    }
}

/// Plugin implementation for authentication methods
pub struct AuthPlugin {
    _name: String,
    _auth: Arc<dyn Authentication>,
}

impl AuthPlugin {
    pub fn new(name: String, auth: Arc<dyn Authentication>) -> Self {
        Self { _name: name, _auth: auth }
    }
}

#[async_trait::async_trait]
impl Plugin for AuthPlugin {
    fn metadata(&self) -> &janus_hub_plugin_interface::PluginMetadata {
        // This is a simplified implementation
        // In a real implementation, you'd store the metadata
        static METADATA: LazyLock<PluginMetadata> = LazyLock::new(|| {
            PluginMetadata::new(
                "auth".to_string(),
                "0.1.0".to_string(),
                "janus-hub".to_string(),
                "Authentication plugin".to_string(),
                "MIT".to_string(),
            )
        });

        &METADATA
    }

    async fn load(&mut self) -> Result<(), PluginError> {
        Ok(())
    }

    async fn initialize(&mut self, _config: serde_json::Value) -> Result<(), PluginError> {
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), PluginError> {
        Ok(())
    }

    async fn health_check(&self) -> Result<janus_hub_plugin_interface::PluginHealth, PluginError> {
        Ok(janus_hub_plugin_interface::PluginHealth::Healthy)
    }

    fn state(&self) -> janus_hub_plugin_interface::PluginState {
        janus_hub_plugin_interface::PluginState::Ready
    }

    fn capabilities(&self) -> Vec<janus_hub_plugin_interface::PluginCapability> {
        vec![]
    }
}
