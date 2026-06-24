use super::{AuthConfig, AuthContext, AuthCredentials, AuthError, AuthResult, AuthUser, Authentication};
use async_trait::async_trait;
use bcrypt::{hash, verify, DEFAULT_COST};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;

/// User record from YAML file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlUser {
    pub user_id: String,
    pub username: String,
    pub email: Option<String>,
    pub password_hash: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub metadata: HashMap<String, String>,
}

/// YAML file authentication
pub struct YamlAuth {
    config: AuthConfig,
    users: Arc<RwLock<HashMap<String, YamlUser>>>,
    users_file: String,
}

impl YamlAuth {
    pub fn new(config: AuthConfig, users_file: String) -> Result<Self, AuthError> {
        let users = Self::load_users(&users_file)?;
        Ok(Self {
            config,
            users: Arc::new(RwLock::new(users)),
            users_file,
        })
    }

    fn load_users(users_file: &str) -> Result<HashMap<String, YamlUser>, AuthError> {
        let path = Path::new(users_file);
        if !path.exists() {
            return Err(AuthError::ConfigurationError(format!(
                "Users file not found: {}",
                users_file
            )));
        }

        let content = fs::read_to_string(path).map_err(|e| {
            AuthError::ConfigurationError(format!("Failed to read users file: {}", e))
        })?;

        let users_map: HashMap<String, YamlUser> = serde_yaml::from_str(&content).map_err(|e| {
            AuthError::ConfigurationError(format!("Failed to parse users file: {}", e))
        })?;

        Ok(users_map)
    }

    pub async fn reload_users(&self) -> Result<(), AuthError> {
        let users = Self::load_users(&self.users_file)?;
        *self.users.write().await = users;
        Ok(())
    }

    pub async fn add_user(&self, user: YamlUser) -> Result<(), AuthError> {
        let mut users = self.users.write().await;
        users.insert(user.username.clone(), user);
        self.save_users(&users).await
    }

    pub async fn remove_user(&self, username: &str) -> Result<(), AuthError> {
        let mut users = self.users.write().await;
        users.remove(username);
        self.save_users(&users).await
    }

    async fn save_users(&self, users: &HashMap<String, YamlUser>) -> Result<(), AuthError> {
        let content = serde_yaml::to_string(users).map_err(|e| {
            AuthError::ConfigurationError(format!("Failed to serialize users: {}", e))
        })?;

        fs::write(&self.users_file, content).map_err(|e| {
            AuthError::ConfigurationError(format!("Failed to write users file: {}", e))
        })?;

        Ok(())
    }

    pub fn hash_password(password: &str) -> Result<String, AuthError> {
        hash(password, DEFAULT_COST)
            .map_err(|e| AuthError::ConfigurationError(format!("Failed to hash password: {}", e)))
    }

    pub fn verify_password(password: &str, hash: &str) -> Result<bool, AuthError> {
        verify(password, hash)
            .map_err(|e| AuthError::AuthenticationFailed(format!("Password verification failed: {}", e)))
    }
}

#[async_trait]
impl Authentication for YamlAuth {
    fn name(&self) -> &str {
        "yaml"
    }

    async fn authenticate(
        &self,
        credentials: AuthCredentials,
        _context: &AuthContext,
    ) -> Result<AuthResult, AuthError> {
        let (username, password) = match credentials {
            AuthCredentials::Basic { username, password } => (username, password),
            _ => {
                return Err(AuthError::InvalidCredentials(
                    "YAML authentication requires Basic credentials".to_string(),
                ))
            }
        };

        let users = self.users.read().await;
        let user = users
            .get(&username)
            .ok_or_else(|| AuthError::UserNotFound(username.clone()))?;

        let is_valid = Self::verify_password(&password, &user.password_hash)?;
        if !is_valid {
            return Err(AuthError::InvalidCredentials("Invalid password".to_string()));
        }

        let auth_user = AuthUser {
            user_id: user.user_id.clone(),
            username: user.username.clone(),
            email: user.email.clone(),
            roles: user.roles.clone(),
            permissions: user.permissions.clone(),
            metadata: user.metadata.clone(),
        };

        Ok(AuthResult {
            user: auth_user,
            token: None,
            expires_at: None,
        })
    }

    async fn validate_token(&self, _token: &str, _context: &AuthContext) -> Result<AuthUser, AuthError> {
        Err(AuthError::TokenError("Token validation not supported for YAML authentication".to_string()))
    }

    async fn refresh_token(&self, _token: &str, _context: &AuthContext) -> Result<AuthResult, AuthError> {
        Err(AuthError::TokenError("Token refresh not supported for YAML authentication".to_string()))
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
        Box::new(YamlAuth::new(self.config.clone(), self.users_file.clone()).unwrap())
    }
}
