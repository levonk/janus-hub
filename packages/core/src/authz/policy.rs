use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::authz::AuthorizationError;

/// Policy decision result
#[derive(Debug, Clone, PartialEq)]
pub enum PolicyDecision {
    Allow,
    Deny,
    NotApplicable,
}

/// Authorization policy with rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    /// Policy identifier
    pub id: String,
    
    /// Policy name
    pub name: String,
    
    /// Policy description
    pub description: String,
    
    /// Policy rules
    pub rules: Vec<PolicyRule>,
    
    /// Policy effect (allow or deny)
    pub effect: PolicyEffect,
    
    /// Whether this policy is enabled
    #[serde(default)]
    pub enabled: bool,
}

/// Policy rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRule {
    /// Rule identifier
    pub id: String,
    
    /// Resource pattern (supports wildcards)
    pub resource: String,
    
    /// Action pattern (supports wildcards)
    pub action: String,
    
    /// Rule conditions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conditions: Option<RuleConditions>,
    
    /// Rule effect (overrides policy effect if specified)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<PolicyEffect>,
}

/// Rule conditions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleConditions {
    /// User conditions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<Vec<String>>,
    
    /// Role conditions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<String>>,
    
    /// Time constraints
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<TimeConstraints>,
    
    /// Custom attributes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<HashMap<String, serde_json::Value>>,
}

/// Time constraints for policy evaluation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeConstraints {
    /// Allowed time windows (ISO 8601 time ranges)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_windows: Option<Vec<String>>,
    
    /// Excluded time windows
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_windows: Option<Vec<String>>,
}

/// Policy effect
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PolicyEffect {
    Allow,
    Deny,
}

/// Policy engine for evaluating authorization policies
#[derive(Debug, Clone, Default)]
pub struct PolicyEngine {
    policies: HashMap<String, Policy>,
}

impl PolicyEngine {
    /// Create a new policy engine
    pub fn new() -> Self {
        Self {
            policies: HashMap::new(),
        }
    }
    
    /// Add a policy to the engine
    pub fn add_policy(&mut self, policy: Policy) {
        self.policies.insert(policy.id.clone(), policy);
    }
    
    /// Remove a policy from the engine
    pub fn remove_policy(&mut self, id: &str) -> Option<Policy> {
        self.policies.remove(id)
    }
    
    /// Get a policy by ID
    pub fn get_policy(&self, id: &str) -> Option<&Policy> {
        self.policies.get(id)
    }
    
    /// Get all policies
    pub fn policies(&self) -> Vec<&Policy> {
        self.policies.values().collect()
    }
    
    /// Evaluate a policy for a given context
    pub fn evaluate(
        &self,
        user_id: &str,
        user_roles: &[String],
        resource: &str,
        action: &str,
    ) -> Result<PolicyDecision, AuthorizationError> {
        let mut final_decision = PolicyDecision::NotApplicable;
        
        for policy in self.policies.values() {
            if !policy.enabled {
                continue;
            }
            
            let decision = self.evaluate_policy(policy, user_id, user_roles, resource, action)?;
            
            match decision {
                PolicyDecision::Deny => {
                    // Deny takes precedence
                    return Ok(PolicyDecision::Deny);
                }
                PolicyDecision::Allow => {
                    final_decision = PolicyDecision::Allow;
                }
                PolicyDecision::NotApplicable => {
                    // Continue evaluating
                }
            }
        }
        
        Ok(final_decision)
    }
    
    /// Evaluate a single policy
    fn evaluate_policy(
        &self,
        policy: &Policy,
        user_id: &str,
        user_roles: &[String],
        resource: &str,
        action: &str,
    ) -> Result<PolicyDecision, AuthorizationError> {
        let mut applicable_rules = Vec::new();
        
        for rule in &policy.rules {
            if self.rule_matches(rule, user_id, user_roles, resource, action) {
                applicable_rules.push(rule);
            }
        }
        
        if applicable_rules.is_empty() {
            return Ok(PolicyDecision::NotApplicable);
        }
        
        // Determine the effect from applicable rules
        // If any rule has an explicit effect, use it
        // Otherwise, use the policy effect
        for rule in &applicable_rules {
            if let Some(effect) = &rule.effect {
                return Ok(match effect {
                    PolicyEffect::Allow => PolicyDecision::Allow,
                    PolicyEffect::Deny => PolicyDecision::Deny,
                });
            }
        }
        
        // Use policy effect
        Ok(match policy.effect {
            PolicyEffect::Allow => PolicyDecision::Allow,
            PolicyEffect::Deny => PolicyDecision::Deny,
        })
    }
    
    /// Check if a rule matches the given context
    fn rule_matches(
        &self,
        rule: &PolicyRule,
        user_id: &str,
        user_roles: &[String],
        resource: &str,
        action: &str,
    ) -> bool {
        // Check resource pattern
        if !self.matches_pattern(&rule.resource, resource) {
            return false;
        }
        
        // Check action pattern
        if !self.matches_pattern(&rule.action, action) {
            return false;
        }
        
        // Check conditions if present
        if let Some(conditions) = &rule.conditions {
            if !self.conditions_match(conditions, user_id, user_roles) {
                return false;
            }
        }
        
        true
    }
    
    /// Check if a pattern matches a value (supports wildcards)
    fn matches_pattern(&self, pattern: &str, value: &str) -> bool {
        if pattern == "*" {
            return true;
        }
        pattern == value
    }
    
    /// Check if conditions match the context
    fn conditions_match(
        &self,
        conditions: &RuleConditions,
        user_id: &str,
        user_roles: &[String],
    ) -> bool {
        // Check user conditions
        if let Some(users) = &conditions.users {
            if !users.contains(&user_id.to_string()) {
                return false;
            }
        }
        
        // Check role conditions
        if let Some(roles) = &conditions.roles {
            let has_role = roles.iter().any(|r| user_roles.contains(r));
            if !has_role {
                return false;
            }
        }
        
        // Time constraints would be checked here
        // For now, we'll skip time-based checks
        
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_policy_creation() {
        let policy = Policy {
            id: "test-policy".to_string(),
            name: "Test Policy".to_string(),
            description: "A test policy".to_string(),
            rules: Vec::new(),
            effect: PolicyEffect::Allow,
            enabled: true,
        };
        
        assert_eq!(policy.id, "test-policy");
        assert_eq!(policy.effect, PolicyEffect::Allow);
    }
    
    #[test]
    fn test_policy_engine_add() {
        let mut engine = PolicyEngine::new();
        let policy = Policy {
            id: "test-policy".to_string(),
            name: "Test Policy".to_string(),
            description: "A test policy".to_string(),
            rules: Vec::new(),
            effect: PolicyEffect::Allow,
            enabled: true,
        };
        
        engine.add_policy(policy);
        assert!(engine.get_policy("test-policy").is_some());
    }
    
    #[test]
    fn test_policy_evaluate_allow() {
        let mut engine = PolicyEngine::new();
        
        let policy = Policy {
            id: "allow-policy".to_string(),
            name: "Allow Policy".to_string(),
            description: "Allow policy".to_string(),
            rules: vec![
                PolicyRule {
                    id: "rule1".to_string(),
                    resource: "tasks".to_string(),
                    action: "read".to_string(),
                    conditions: None,
                    effect: None,
                },
            ],
            effect: PolicyEffect::Allow,
            enabled: true,
        };
        
        engine.add_policy(policy);
        
        let decision = engine
            .evaluate("user1", &["admin".to_string()], "tasks", "read")
            .unwrap();
        
        assert_eq!(decision, PolicyDecision::Allow);
    }
    
    #[test]
    fn test_policy_evaluate_deny() {
        let mut engine = PolicyEngine::new();
        
        let policy = Policy {
            id: "deny-policy".to_string(),
            name: "Deny Policy".to_string(),
            description: "Deny policy".to_string(),
            rules: vec![
                PolicyRule {
                    id: "rule1".to_string(),
                    resource: "tasks".to_string(),
                    action: "delete".to_string(),
                    conditions: None,
                    effect: None,
                },
            ],
            effect: PolicyEffect::Deny,
            enabled: true,
        };
        
        engine.add_policy(policy);
        
        let decision = engine
            .evaluate("user1", &["user".to_string()], "tasks", "delete")
            .unwrap();
        
        assert_eq!(decision, PolicyDecision::Deny);
    }
    
    #[test]
    fn test_policy_wildcard() {
        let mut engine = PolicyEngine::new();
        
        let policy = Policy {
            id: "wildcard-policy".to_string(),
            name: "Wildcard Policy".to_string(),
            description: "Wildcard policy".to_string(),
            rules: vec![
                PolicyRule {
                    id: "rule1".to_string(),
                    resource: "*".to_string(),
                    action: "read".to_string(),
                    conditions: None,
                    effect: None,
                },
            ],
            effect: PolicyEffect::Allow,
            enabled: true,
        };
        
        engine.add_policy(policy);
        
        let decision = engine
            .evaluate("user1", &["admin".to_string()], "resources", "read")
            .unwrap();
        
        assert_eq!(decision, PolicyDecision::Allow);
    }
    
    #[test]
    fn test_policy_role_conditions() {
        let mut engine = PolicyEngine::new();
        
        let policy = Policy {
            id: "role-policy".to_string(),
            name: "Role Policy".to_string(),
            description: "Role-based policy".to_string(),
            rules: vec![
                PolicyRule {
                    id: "rule1".to_string(),
                    resource: "tasks".to_string(),
                    action: "write".to_string(),
                    conditions: Some(RuleConditions {
                        users: None,
                        roles: Some(vec!["admin".to_string()]),
                        time: None,
                        attributes: None,
                    }),
                    effect: None,
                },
            ],
            effect: PolicyEffect::Allow,
            enabled: true,
        };
        
        engine.add_policy(policy);
        
        // Admin should have access
        let decision = engine
            .evaluate("user1", &["admin".to_string()], "tasks", "write")
            .unwrap();
        assert_eq!(decision, PolicyDecision::Allow);
        
        // Regular user should not
        let decision = engine
            .evaluate("user2", &["user".to_string()], "tasks", "write")
            .unwrap();
        assert_eq!(decision, PolicyDecision::NotApplicable);
    }
}
