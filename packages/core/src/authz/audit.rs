use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::authz::PolicyDecision;

/// Authorization audit log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationAuditLog {
    /// Unique ID for the audit entry
    pub id: String,
    
    /// User ID being authorized
    pub user_id: String,
    
    /// Resource being accessed
    pub resource: String,
    
    /// Action being performed
    pub action: String,
    
    /// Authorization decision
    pub decision: AuditDecision,
    
    /// Timestamp of the authorization check
    pub timestamp: DateTime<Utc>,
    
    /// Optional context information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<serde_json::Value>,
    
    /// Reason for the decision (if available)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Audit decision
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AuditDecision {
    Allow,
    Deny,
    Error,
}

impl From<PolicyDecision> for AuditDecision {
    fn from(decision: PolicyDecision) -> Self {
        match decision {
            PolicyDecision::Allow => AuditDecision::Allow,
            PolicyDecision::Deny => AuditDecision::Deny,
            PolicyDecision::NotApplicable => AuditDecision::Deny,
        }
    }
}

/// Authorization audit logger
pub trait AuthorizationAuditLogger: Send + Sync {
    /// Log an authorization decision
    fn log(&self, entry: AuthorizationAuditLog) -> Result<(), AuditError>;
    
    /// Log an authorization allow decision
    fn log_allow(&self, user_id: &str, resource: &str, action: &str) {
        let entry = AuthorizationAuditLog {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            resource: resource.to_string(),
            action: action.to_string(),
            decision: AuditDecision::Allow,
            timestamp: Utc::now(),
            context: None,
            reason: None,
        };
        let _ = self.log(entry);
    }
    
    /// Log an authorization deny decision
    fn log_deny(&self, user_id: &str, resource: &str, action: &str, reason: Option<String>) {
        let entry = AuthorizationAuditLog {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            resource: resource.to_string(),
            action: action.to_string(),
            decision: AuditDecision::Deny,
            timestamp: Utc::now(),
            context: None,
            reason,
        };
        let _ = self.log(entry);
    }
    
    /// Log an authorization error
    fn log_error(&self, user_id: &str, resource: &str, action: &str, error: &str) {
        let entry = AuthorizationAuditLog {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            resource: resource.to_string(),
            action: action.to_string(),
            decision: AuditDecision::Error,
            timestamp: Utc::now(),
            context: None,
            reason: Some(error.to_string()),
        };
        let _ = self.log(entry);
    }
}

/// Audit error
#[derive(Debug, thiserror::Error)]
pub enum AuditError {
    #[error("Failed to write audit log: {0}")]
    WriteError(String),
    
    #[error("Audit log storage error: {0}")]
    StorageError(String),
    
    #[error("Audit log serialization error: {0}")]
    SerializationError(String),
}

/// In-memory audit logger (for testing)
#[derive(Debug, Clone, Default)]
pub struct InMemoryAuditLogger {
    logs: Arc<std::sync::Mutex<Vec<AuthorizationAuditLog>>>,
}

impl InMemoryAuditLogger {
    /// Create a new in-memory audit logger
    pub fn new() -> Self {
        Self {
            logs: Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }
    
    /// Get all logged entries
    pub fn get_logs(&self) -> Vec<AuthorizationAuditLog> {
        self.logs.lock().unwrap().clone()
    }
    
    /// Clear all logs
    pub fn clear(&self) {
        self.logs.lock().unwrap().clear();
    }
    
    /// Get logs for a specific user
    pub fn get_user_logs(&self, user_id: &str) -> Vec<AuthorizationAuditLog> {
        self.logs
            .lock()
            .unwrap()
            .iter()
            .filter(|log| log.user_id == user_id)
            .cloned()
            .collect()
    }
}

impl AuthorizationAuditLogger for InMemoryAuditLogger {
    fn log(&self, entry: AuthorizationAuditLog) -> Result<(), AuditError> {
        self.logs
            .lock()
            .map_err(|e| AuditError::WriteError(e.to_string()))?
            .push(entry);
        Ok(())
    }
}

/// Stdout audit logger (for development)
#[derive(Debug, Clone, Default)]
pub struct StdoutAuditLogger;

impl StdoutAuditLogger {
    /// Create a new stdout audit logger
    pub fn new() -> Self {
        Self
    }
}

impl AuthorizationAuditLogger for StdoutAuditLogger {
    fn log(&self, entry: AuthorizationAuditLog) -> Result<(), AuditError> {
        let json = serde_json::to_string_pretty(&entry)
            .map_err(|e| AuditError::SerializationError(e.to_string()))?;
        println!("{}", json);
        Ok(())
    }
}

/// No-op audit logger (when audit logging is disabled)
#[derive(Debug, Clone, Default)]
pub struct NoOpAuditLogger;

impl AuthorizationAuditLogger for NoOpAuditLogger {
    fn log(&self, _entry: AuthorizationAuditLog) -> Result<(), AuditError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_in_memory_audit_logger() {
        let logger = InMemoryAuditLogger::new();
        
        logger.log_allow("user1", "tasks", "read");
        logger.log_deny("user1", "tasks", "delete", Some("Insufficient permissions".to_string()));
        
        let logs = logger.get_logs();
        assert_eq!(logs.len(), 2);
        assert_eq!(logs[0].decision, AuditDecision::Allow);
        assert_eq!(logs[1].decision, AuditDecision::Deny);
    }
    
    #[test]
    fn test_in_memory_audit_logger_user_filter() {
        let logger = InMemoryAuditLogger::new();
        
        logger.log_allow("user1", "tasks", "read");
        logger.log_allow("user2", "tasks", "read");
        
        let user1_logs = logger.get_user_logs("user1");
        assert_eq!(user1_logs.len(), 1);
        assert_eq!(user1_logs[0].user_id, "user1");
    }
    
    #[test]
    fn test_in_memory_audit_logger_clear() {
        let logger = InMemoryAuditLogger::new();
        
        logger.log_allow("user1", "tasks", "read");
        logger.clear();
        
        let logs = logger.get_logs();
        assert_eq!(logs.len(), 0);
    }
    
    #[test]
    fn test_stdout_audit_logger() {
        let logger = StdoutAuditLogger::new();
        
        let entry = AuthorizationAuditLog {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: "user1".to_string(),
            resource: "tasks".to_string(),
            action: "read".to_string(),
            decision: AuditDecision::Allow,
            timestamp: Utc::now(),
            context: None,
            reason: None,
        };
        
        assert!(logger.log(entry).is_ok());
    }
    
    #[test]
    fn test_noop_audit_logger() {
        let logger = NoOpAuditLogger;
        
        let entry = AuthorizationAuditLog {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: "user1".to_string(),
            resource: "tasks".to_string(),
            action: "read".to_string(),
            decision: AuditDecision::Allow,
            timestamp: Utc::now(),
            context: None,
            reason: None,
        };
        
        assert!(logger.log(entry).is_ok());
    }
    
    #[test]
    fn test_audit_decision_conversion() {
        assert_eq!(AuditDecision::from(PolicyDecision::Allow), AuditDecision::Allow);
        assert_eq!(AuditDecision::from(PolicyDecision::Deny), AuditDecision::Deny);
        assert_eq!(AuditDecision::from(PolicyDecision::NotApplicable), AuditDecision::Deny);
    }
}
