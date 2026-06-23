use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub data: serde_json::Value,
    pub timestamp: Instant,
    pub ttl: Duration,
}

impl CacheEntry {
    pub fn new(data: serde_json::Value, ttl: Duration) -> Self {
        Self {
            data,
            timestamp: Instant::now(),
            ttl,
        }
    }

    pub fn is_expired(&self) -> bool {
        self.timestamp.elapsed() > self.ttl
    }
}

#[derive(Debug, Clone)]
pub struct TranslationCache {
    entries: HashMap<String, CacheEntry>,
    default_ttl: Duration,
    max_entries: usize,
}

impl TranslationCache {
    pub fn new(default_ttl: Duration, max_entries: usize) -> Self {
        Self {
            entries: HashMap::new(),
            default_ttl,
            max_entries,
        }
    }

    pub fn get(&self, key: &str) -> Option<&serde_json::Value> {
        if let Some(entry) = self.entries.get(key) {
            if !entry.is_expired() {
                return Some(&entry.data);
            }
        }
        None
    }

    pub fn set(&mut self, key: String, data: serde_json::Value) {
        if self.entries.len() >= self.max_entries {
            self.evict_oldest();
        }

        let entry = CacheEntry::new(data, self.default_ttl);
        self.entries.insert(key, entry);
    }

    pub fn set_with_ttl(&mut self, key: String, data: serde_json::Value, ttl: Duration) {
        if self.entries.len() >= self.max_entries {
            self.evict_oldest();
        }

        let entry = CacheEntry::new(data, ttl);
        self.entries.insert(key, entry);
    }

    pub fn invalidate(&mut self, key: &str) {
        self.entries.remove(key);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn cleanup_expired(&mut self) {
        self.entries
            .retain(|_, entry| !entry.is_expired());
    }

    fn evict_oldest(&mut self) {
        if let Some(oldest_key) = self
            .entries
            .iter()
            .min_by_key(|(_, entry)| entry.timestamp)
            .map(|(k, _)| k.clone())
        {
            self.entries.remove(&oldest_key);
        }
    }

    pub fn get_entry_count(&self) -> usize {
        self.entries.len()
    }

    pub fn stats(&self) -> CacheStats {
        let expired_count = self
            .entries
            .values()
            .filter(|entry| entry.is_expired())
            .count();

        CacheStats {
            total_entries: self.entries.len(),
            expired_entries: expired_count,
            active_entries: self.entries.len() - expired_count,
            max_entries: self.max_entries,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    pub total_entries: usize,
    pub expired_entries: usize,
    pub active_entries: usize,
    pub max_entries: usize,
}

impl Default for TranslationCache {
    fn default() -> Self {
        Self::new(Duration::from_secs(300), 1000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_set_get() {
        let mut cache = TranslationCache::new(Duration::from_secs(60), 100);
        let data = serde_json::json!({"test": "value"});
        
        cache.set("key1".to_string(), data.clone());
        assert_eq!(cache.get("key1"), Some(&data));
    }

    #[test]
    fn test_cache_expiration() {
        let mut cache = TranslationCache::new(Duration::from_millis(10), 100);
        let data = serde_json::json!({"test": "value"});
        
        cache.set("key1".to_string(), data);
        std::thread::sleep(Duration::from_millis(20));
        assert!(cache.get("key1").is_none());
    }

    #[test]
    fn test_cache_invalidation() {
        let mut cache = TranslationCache::new(Duration::from_secs(60), 100);
        let data = serde_json::json!({"test": "value"});
        
        cache.set("key1".to_string(), data);
        cache.invalidate("key1");
        assert!(cache.get("key1").is_none());
    }

    #[test]
    fn test_cache_cleanup() {
        let mut cache = TranslationCache::new(Duration::from_millis(10), 100);
        cache.set("key1".to_string(), serde_json::json!({"test": "value1"}));
        cache.set("key2".to_string(), serde_json::json!({"test": "value2"}));
        
        std::thread::sleep(Duration::from_millis(20));
        cache.cleanup_expired();
        
        assert_eq!(cache.stats().active_entries, 0);
    }
}
