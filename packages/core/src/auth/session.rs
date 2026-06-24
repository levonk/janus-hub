use super::{AuthConfig, AuthError, AuthUser};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Session information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub session_id: String,
    pub user_id: String,
    pub username: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub last_activity: chrono::DateTime<chrono::Utc>,
    pub metadata: HashMap<String, String>,
}

/// Session manager
pub struct SessionManager {
    config: AuthConfig,
    sessions: Arc<RwLock<HashMap<String, Session>>>,
    user_sessions: Arc<RwLock<HashMap<String, Vec<String>>>>, // user_id -> session_ids
}

impl SessionManager {
    pub fn new(config: AuthConfig) -> Self {
        Self {
            config,
            sessions: Arc::new(RwLock::new(HashMap::new())),
            user_sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn create_session(&self, user: &AuthUser) -> Result<Session, AuthError> {
        let session_config = self.config.session.as_ref().ok_or_else(|| {
            AuthError::ConfigurationError("Session configuration not provided".to_string())
        })?;

        // Check if user has too many sessions
        let user_sessions = self.user_sessions.read().await;
        let session_count = user_sessions.get(&user.user_id).map(|v| v.len()).unwrap_or(0);
        if session_count >= session_config.max_sessions_per_user {
            return Err(AuthError::SessionError(format!(
                "Maximum sessions ({}) reached for user {}",
                session_config.max_sessions_per_user, user.user_id
            )));
        }
        drop(user_sessions);

        let session_id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let expires_at = now + Duration::minutes(session_config.timeout_minutes);

        let session = Session {
            session_id: session_id.clone(),
            user_id: user.user_id.clone(),
            username: user.username.clone(),
            created_at: now,
            expires_at,
            last_activity: now,
            metadata: HashMap::new(),
        };

        // Add session to sessions map
        let mut sessions = self.sessions.write().await;
        sessions.insert(session_id.clone(), session.clone());

        // Add session to user_sessions map
        let mut user_sessions = self.user_sessions.write().await;
        user_sessions
            .entry(user.user_id.clone())
            .or_insert_with(Vec::new)
            .push(session_id.clone());

        Ok(session)
    }

    pub async fn get_session(&self, session_id: &str) -> Result<Session, AuthError> {
        let sessions = self.sessions.read().await;
        let session = sessions.get(session_id).ok_or_else(|| {
            AuthError::SessionError(format!("Session not found: {}", session_id))
        })?;

        // Check if session has expired
        if Utc::now() > session.expires_at {
            return Err(AuthError::SessionError("Session has expired".to_string()));
        }

        Ok(session.clone())
    }

    pub async fn update_session_activity(&self, session_id: &str) -> Result<(), AuthError> {
        let mut sessions = self.sessions.write().await;
        if let Some(session) = sessions.get_mut(session_id) {
            session.last_activity = Utc::now();
            Ok(())
        } else {
            Err(AuthError::SessionError(format!("Session not found: {}", session_id)))
        }
    }

    pub async fn revoke_session(&self, session_id: &str) -> Result<(), AuthError> {
        let mut sessions = self.sessions.write().await;
        let session = sessions.remove(session_id).ok_or_else(|| {
            AuthError::SessionError(format!("Session not found: {}", session_id))
        })?;

        // Remove session from user_sessions map
        let mut user_sessions = self.user_sessions.write().await;
        if let Some(user_session_ids) = user_sessions.get_mut(&session.user_id) {
            user_session_ids.retain(|id| id != session_id);
            if user_session_ids.is_empty() {
                user_sessions.remove(&session.user_id);
            }
        }

        Ok(())
    }

    pub async fn revoke_user_sessions(&self, user_id: &str) -> Result<(), AuthError> {
        let user_sessions = self.user_sessions.read().await;
        let session_ids = user_sessions.get(user_id).cloned().unwrap_or_default();
        drop(user_sessions);

        for session_id in session_ids {
            self.revoke_session(&session_id).await?;
        }

        Ok(())
    }

    pub async fn cleanup_expired_sessions(&self) -> Result<usize, AuthError> {
        let mut sessions = self.sessions.write().await;
        let now = Utc::now();

        let expired_ids: Vec<String> = sessions
            .iter()
            .filter(|(_, session)| now > session.expires_at)
            .map(|(id, _)| id.clone())
            .collect();

        for session_id in &expired_ids {
            if let Some(session) = sessions.remove(session_id) {
                // Remove from user_sessions
                let mut user_sessions = self.user_sessions.write().await;
                if let Some(user_session_ids) = user_sessions.get_mut(&session.user_id) {
                    user_session_ids.retain(|id| id != session_id);
                    if user_session_ids.is_empty() {
                        user_sessions.remove(&session.user_id);
                    }
                }
            }
        }

        Ok(expired_ids.len())
    }

    pub async fn get_user_sessions(&self, user_id: &str) -> Result<Vec<Session>, AuthError> {
        let user_sessions = self.user_sessions.read().await;
        let session_ids = user_sessions.get(user_id).cloned().unwrap_or_default();
        drop(user_sessions);

        let sessions = self.sessions.read().await;
        let mut result = Vec::new();
        for session_id in session_ids {
            if let Some(session) = sessions.get(&session_id) {
                // Check if session has expired
                if Utc::now() <= session.expires_at {
                    result.push(session.clone());
                }
            }
        }

        Ok(result)
    }

    pub async fn session_count(&self) -> usize {
        self.sessions.read().await.len()
    }

    pub async fn user_session_count(&self, user_id: &str) -> usize {
        let user_sessions = self.user_sessions.read().await;
        user_sessions.get(user_id).map(|v| v.len()).unwrap_or(0)
    }
}
