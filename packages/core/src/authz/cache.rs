use std::collections::HashMap;
use std::time::{Duration, Instant};
use crate::authz::{Permission, PermissionSet};

/// Cached permission set with expiration
#[derive(Clone)]
struct CachedPermissionSet {
    permissions: PermissionSet,
    cached_at: Instant,
    ttl: Duration,
}

impl CachedPermissionSet {
    fn new(permissions: PermissionSet, ttl: Duration) -> Self {
        Self {
            permissions,
            cached_at: Instant::now(),
            ttl,
        }
    }
    
    fn is_expired(&self) -> bool {
        self.cached_at.elapsed() > self.ttl
    }
    
    fn is_granted(&self, resource: &str, action: &str) -> bool {
        self.permissions.is_granted(resource, action)
    }
}

/// Permission cache for performance optimization
#[derive(Clone)]
pub struct PermissionCache {
    cache: HashMap<String, CachedPermissionSet>,
    default_ttl: Duration,
}

impl PermissionCache {
    /// Create a new permission cache with default TTL
    pub fn new(default_ttl: Duration) -> Self {
        Self {
            cache: HashMap::new(),
            default_ttl,
        }
    }
    
    /// Create a new permission cache with 5-minute default TTL
    pub fn with_default_ttl() -> Self {
        Self::new(Duration::from_secs(300))
    }
    
    /// Get cached permissions for a user
    pub fn get(&self, user_id: &str) -> Option<&PermissionSet> {
        self.cache.get(user_id).and_then(|cached| {
            if cached.is_expired() {
                None
            } else {
                Some(&cached.permissions)
            }
        })
    }
    
    /// Check if a user has permission (using cache)
    pub fn is_granted(&self, user_id: &str, resource: &str, action: &str) -> Option<bool> {
        self.cache.get(user_id).and_then(|cached| {
            if cached.is_expired() {
                None
            } else {
                Some(cached.is_granted(resource, action))
            }
        })
    }
    
    /// Cache permissions for a user
    pub fn set(&mut self, user_id: String, permissions: PermissionSet) {
        self.cache.insert(
            user_id,
            CachedPermissionSet::new(permissions, self.default_ttl),
        );
    }
    
    /// Cache permissions for a user with custom TTL
    pub fn set_with_ttl(&mut self, user_id: String, permissions: PermissionSet, ttl: Duration) {
        self.cache.insert(
            user_id,
            CachedPermissionSet::new(permissions, ttl),
        );
    }
    
    /// Invalidate cache for a specific user
    pub fn invalidate(&mut self, user_id: &str) {
        self.cache.remove(user_id);
    }
    
    /// Invalidate all cache entries
    pub fn invalidate_all(&mut self) {
        self.cache.clear();
    }
    
    /// Clean up expired cache entries
    pub fn cleanup(&mut self) {
        self.cache.retain(|_, cached| !cached.is_expired());
    }
    
    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        let total = self.cache.len();
        let expired = self.cache.values().filter(|c| c.is_expired()).count();
        let active = total - expired;
        
        CacheStats {
            total_entries: total,
            active_entries: active,
            expired_entries: expired,
        }
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub total_entries: usize,
    pub active_entries: usize,
    pub expired_entries: usize,
}

impl Default for PermissionCache {
    fn default() -> Self {
        Self::with_default_ttl()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cache_set_get() {
        let mut cache = PermissionCache::with_default_ttl();
        
        let mut permissions = PermissionSet::new();
        permissions.add(Permission::allow("tasks".to_string(), "read".to_string()));
        
        cache.set("user1".to_string(), permissions);
        
        let retrieved = cache.get("user1");
        assert!(retrieved.is_some());
        assert!(retrieved.unwrap().is_granted("tasks", "read"));
    }
    
    #[test]
    fn test_cache_is_granted() {
        let mut cache = PermissionCache::with_default_ttl();
        
        let mut permissions = PermissionSet::new();
        permissions.add(Permission::allow("tasks".to_string(), "read".to_string()));
        
        cache.set("user1".to_string(), permissions);
        
        assert!(cache.is_granted("user1", "tasks", "read").unwrap());
        assert!(!cache.is_granted("user1", "tasks", "write").unwrap());
    }
    
    #[test]
    fn test_cache_invalidate() {
        let mut cache = PermissionCache::with_default_ttl();
        
        let mut permissions = PermissionSet::new();
        permissions.add(Permission::allow("tasks".to_string(), "read".to_string()));
        
        cache.set("user1".to_string(), permissions);
        cache.invalidate("user1");
        
        assert!(cache.get("user1").is_none());
    }
    
    #[test]
    fn test_cache_invalidate_all() {
        let mut cache = PermissionCache::with_default_ttl();
        
        let permissions = PermissionSet::new();
        cache.set("user1".to_string(), permissions.clone());
        cache.set("user2".to_string(), permissions);
        
        cache.invalidate_all();
        
        assert!(cache.get("user1").is_none());
        assert!(cache.get("user2").is_none());
    }
    
    #[test]
    fn test_cache_expiration() {
        let mut cache = PermissionCache::new(Duration::from_millis(100));
        
        let mut permissions = PermissionSet::new();
        permissions.add(Permission::allow("tasks".to_string(), "read".to_string()));
        
        cache.set("user1".to_string(), permissions);
        
        // Should be available immediately
        assert!(cache.get("user1").is_some());
        
        // Wait for expiration
        std::thread::sleep(Duration::from_millis(150));
        
        // Should be expired
        assert!(cache.get("user1").is_none());
    }
    
    #[test]
    fn test_cache_cleanup() {
        let mut cache = PermissionCache::new(Duration::from_millis(100));
        
        let permissions = PermissionSet::new();
        cache.set("user1".to_string(), permissions.clone());
        cache.set("user2".to_string(), permissions);
        
        // Wait for expiration
        std::thread::sleep(Duration::from_millis(150));
        
        cache.cleanup();
        
        let stats = cache.stats();
        assert_eq!(stats.total_entries, 0);
        assert_eq!(stats.active_entries, 0);
    }
    
    #[test]
    fn test_cache_stats() {
        let mut cache = PermissionCache::new(Duration::from_millis(100));
        
        let permissions = PermissionSet::new();
        cache.set("user1".to_string(), permissions.clone());
        cache.set("user2".to_string(), permissions);
        
        let stats = cache.stats();
        assert_eq!(stats.total_entries, 2);
        assert_eq!(stats.active_entries, 2);
        assert_eq!(stats.expired_entries, 0);
    }
}
