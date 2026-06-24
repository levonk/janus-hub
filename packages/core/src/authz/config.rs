use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use crate::authz::{Role, Policy, AuthorizationError};

/// Authorization configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationConfig {
    /// Roles configuration
    pub roles: Vec<Role>,
    
    /// Policies configuration
    pub policies: Vec<Policy>,
    
    /// Cache configuration
    #[serde(default)]
    pub cache: CacheConfig,
    
    /// Audit configuration
    #[serde(default)]
    pub audit: AuditConfig,
}

/// Cache configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    /// Enable permission caching
    #[serde(default = "default_cache_enabled")]
    pub enabled: bool,
    
    /// Cache TTL in seconds
    #[serde(default = "default_cache_ttl")]
    pub ttl_seconds: u64,
}

fn default_cache_enabled() -> bool {
    true
}

fn default_cache_ttl() -> u64 {
    300 // 5 minutes
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            enabled: default_cache_enabled(),
            ttl_seconds: default_cache_ttl(),
        }
    }
}

/// Audit configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditConfig {
    /// Enable authorization audit logging
    #[serde(default = "default_audit_enabled")]
    pub enabled: bool,
    
    /// Log authorization decisions
    #[serde(default = "default_audit_log_decisions")]
    pub log_decisions: bool,
    
    /// Log authorization failures
    #[serde(default = "default_audit_log_failures")]
    pub log_failures: bool,
}

fn default_audit_enabled() -> bool {
    true
}

fn default_audit_log_decisions() -> bool {
    true
}

fn default_audit_log_failures() -> bool {
    true
}

impl Default for AuditConfig {
    fn default() -> Self {
        Self {
            enabled: default_audit_enabled(),
            log_decisions: default_audit_log_decisions(),
            log_failures: default_audit_log_failures(),
        }
    }
}

impl Default for AuthorizationConfig {
    fn default() -> Self {
        Self {
            roles: Vec::new(),
            policies: Vec::new(),
            cache: CacheConfig::default(),
            audit: AuditConfig::default(),
        }
    }
}

impl AuthorizationConfig {
    /// Load authorization configuration from a YAML file
    pub fn from_yaml_file<P: AsRef<Path>>(path: P) -> Result<Self, AuthorizationError> {
        let content = fs::read_to_string(path)
            .map_err(|e| AuthorizationError::ConfigError(format!("Failed to read config file: {}", e)))?;
        
        Self::from_yaml(&content)
    }
    
    /// Load authorization configuration from YAML string
    pub fn from_yaml(content: &str) -> Result<Self, AuthorizationError> {
        serde_yaml::from_str(content)
            .map_err(|e| AuthorizationError::ConfigError(format!("Failed to parse YAML: {}", e)))
    }
    
    /// Convert authorization configuration to YAML string
    pub fn to_yaml(&self) -> Result<String, AuthorizationError> {
        serde_yaml::to_string(self)
            .map_err(|e| AuthorizationError::ConfigError(format!("Failed to serialize YAML: {}", e)))
    }
    
    /// Save authorization configuration to a YAML file
    pub fn to_yaml_file<P: AsRef<Path>>(&self, path: P) -> Result<(), AuthorizationError> {
        let yaml = self.to_yaml()?;
        fs::write(path, yaml)
            .map_err(|e| AuthorizationError::ConfigError(format!("Failed to write config file: {}", e)))?;
        Ok(())
    }
    
    /// Validate the configuration
    pub fn validate(&self) -> Result<(), AuthorizationError> {
        // Check for duplicate role IDs
        let mut role_ids = std::collections::HashSet::new();
        for role in &self.roles {
            if !role_ids.insert(&role.id) {
                return Err(AuthorizationError::ConfigError(format!("Duplicate role ID: {}", role.id)));
            }
        }
        
        // Check for duplicate policy IDs
        let mut policy_ids = std::collections::HashSet::new();
        for policy in &self.policies {
            if !policy_ids.insert(&policy.id) {
                return Err(AuthorizationError::ConfigError(format!("Duplicate policy ID: {}", policy.id)));
            }
        }
        
        // Validate role parent references
        for role in &self.roles {
            if let Some(parent_id) = &role.parent {
                if !self.roles.iter().any(|r| &r.id == parent_id) {
                    return Err(AuthorizationError::ConfigError(format!(
                        "Role {} references non-existent parent role: {}",
                        role.id, parent_id
                    )));
                }
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authz::PolicyEffect;
    
    #[test]
    fn test_config_default() {
        let config = AuthorizationConfig::default();
        assert!(config.roles.is_empty());
        assert!(config.policies.is_empty());
        assert!(config.cache.enabled);
        assert!(config.audit.enabled);
    }
    
    #[test]
    fn test_config_yaml_roundtrip() {
        let mut config = AuthorizationConfig::default();
        
        let role = Role::new("admin".to_string(), "Admin".to_string(), "Admin role".to_string());
        config.roles.push(role);
        
        let policy = Policy {
            id: "test-policy".to_string(),
            name: "Test Policy".to_string(),
            description: "Test".to_string(),
            rules: Vec::new(),
            effect: PolicyEffect::Allow,
            enabled: true,
        };
        config.policies.push(policy);
        
        let yaml = config.to_yaml().unwrap();
        let parsed = AuthorizationConfig::from_yaml(&yaml).unwrap();
        
        assert_eq!(parsed.roles.len(), 1);
        assert_eq!(parsed.policies.len(), 1);
    }
    
    #[test]
    fn test_config_validate_duplicate_roles() {
        let mut config = AuthorizationConfig::default();
        
        let role1 = Role::new("admin".to_string(), "Admin".to_string(), "Admin role".to_string());
        let role2 = Role::new("admin".to_string(), "Admin2".to_string(), "Admin2 role".to_string());
        
        config.roles.push(role1);
        config.roles.push(role2);
        
        assert!(config.validate().is_err());
    }
    
    #[test]
    fn test_config_validate_invalid_parent() {
        let mut config = AuthorizationConfig::default();
        
        let mut role = Role::new("child".to_string(), "Child".to_string(), "Child role".to_string());
        role.parent = Some("nonexistent".to_string());
        
        config.roles.push(role);
        
        assert!(config.validate().is_err());
    }
    
    #[test]
    fn test_config_validate_valid_parent() {
        let mut config = AuthorizationConfig::default();
        
        let parent = Role::new("parent".to_string(), "Parent".to_string(), "Parent role".to_string());
        let mut child = Role::new("child".to_string(), "Child".to_string(), "Child role".to_string());
        child.parent = Some("parent".to_string());
        
        config.roles.push(parent);
        config.roles.push(child);
        
        assert!(config.validate().is_ok());
    }
}
