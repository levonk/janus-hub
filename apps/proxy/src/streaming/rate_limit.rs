use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    pub max_requests_per_minute: u32,
    pub max_connections_per_ip: u32,
    pub cleanup_interval: Duration,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            max_requests_per_minute: 60,
            max_connections_per_ip: 10,
            cleanup_interval: Duration::from_secs(60),
        }
    }
}

#[derive(Clone)]
struct ClientRateLimit {
    request_count: u32,
    connection_count: u32,
    last_reset: Instant,
}

pub struct RateLimiter {
    config: RateLimitConfig,
    clients: Arc<RwLock<HashMap<String, ClientRateLimit>>>,
}

impl RateLimiter {
    pub fn new(config: RateLimitConfig) -> Self {
        Self {
            config,
            clients: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn with_default_config() -> Self {
        Self::new(RateLimitConfig::default())
    }

    pub async fn check_rate_limit(&self, client_ip: &str) -> Result<(), String> {
        let mut clients = self.clients.write().await;
        let now = Instant::now();
        
        let client_limit = clients.entry(client_ip.to_string()).or_insert(ClientRateLimit {
            request_count: 0,
            connection_count: 0,
            last_reset: now,
        });

        // Reset if time window has passed
        if now.duration_since(client_limit.last_reset) > Duration::from_secs(60) {
            client_limit.request_count = 0;
            client_limit.last_reset = now;
        }

        // Check request rate limit
        if client_limit.request_count >= self.config.max_requests_per_minute {
            return Err(format!("Rate limit exceeded: {} requests per minute", self.config.max_requests_per_minute));
        }

        client_limit.request_count += 1;
        Ok(())
    }

    pub async fn check_connection_limit(&self, client_ip: &str) -> Result<(), String> {
        let mut clients = self.clients.write().await;
        
        let client_limit = clients.entry(client_ip.to_string()).or_insert(ClientRateLimit {
            request_count: 0,
            connection_count: 0,
            last_reset: Instant::now(),
        });

        // Check connection limit
        if client_limit.connection_count >= self.config.max_connections_per_ip {
            return Err(format!("Connection limit exceeded: {} connections per IP", self.config.max_connections_per_ip));
        }

        client_limit.connection_count += 1;
        Ok(())
    }

    pub async fn release_connection(&self, client_ip: &str) {
        let mut clients = self.clients.write().await;
        if let Some(client_limit) = clients.get_mut(client_ip) {
            client_limit.connection_count = client_limit.connection_count.saturating_sub(1);
        }
    }

    pub async fn cleanup_expired(&self) {
        let mut clients = self.clients.write().await;
        let now = Instant::now();
        
        clients.retain(|_, client_limit| {
            now.duration_since(client_limit.last_reset) < self.config.cleanup_interval * 2
        });
    }

    pub async fn get_client_stats(&self, client_ip: &str) -> Option<(u32, u32)> {
        let clients = self.clients.read().await;
        clients.get(client_ip).map(|limit| (limit.request_count, limit.connection_count))
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::with_default_config()
    }
}