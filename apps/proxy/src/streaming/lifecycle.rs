use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use uuid::Uuid;

pub type ConnectionId = String;

#[derive(Debug, Clone, PartialEq)]
pub enum ConnectionState {
    Connecting,
    Connected,
    Disconnecting,
    Disconnected,
    Error(String),
}

#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub id: ConnectionId,
    pub state: ConnectionState,
    pub connected_at: Instant,
    pub last_activity: Instant,
    pub stream_type: StreamType,
    pub metadata: HashMap<String, String>,
}

impl ConnectionInfo {
    pub fn new(stream_type: StreamType) -> Self {
        let now = Instant::now();
        Self {
            id: Uuid::new_v4().to_string(),
            state: ConnectionState::Connecting,
            connected_at: now,
            last_activity: now,
            stream_type,
            metadata: HashMap::new(),
        }
    }

    pub fn duration(&self) -> Duration {
        self.connected_at.elapsed()
    }

    pub fn idle_time(&self) -> Duration {
        self.last_activity.elapsed()
    }

    pub fn is_expired(&self, timeout: Duration) -> bool {
        self.idle_time() > timeout
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum StreamType {
    Sse,
    WebSocket,
}

pub struct ConnectionManager {
    connections: Arc<RwLock<HashMap<ConnectionId, ConnectionInfo>>>,
    connection_timeout: Duration,
}

impl ConnectionManager {
    pub fn new(connection_timeout: Duration) -> Self {
        Self {
            connections: Arc::new(RwLock::new(HashMap::new())),
            connection_timeout,
        }
    }

    pub fn with_default_timeout() -> Self {
        Self::new(Duration::from_secs(300)) // 5 minutes default
    }

    pub async fn register_connection(&self, stream_type: StreamType) -> ConnectionId {
        let connection = ConnectionInfo::new(stream_type);
        let id = connection.id.clone();

        let mut connections = self.connections.write().await;
        connections.insert(id.clone(), connection);

        id
    }

    pub async fn update_state(&self, id: &ConnectionId, state: ConnectionState) {
        let mut connections = self.connections.write().await;
        if let Some(connection) = connections.get_mut(id) {
            connection.state = state;
            connection.last_activity = Instant::now();
        }
    }

    pub async fn update_activity(&self, id: &ConnectionId) {
        let mut connections = self.connections.write().await;
        if let Some(connection) = connections.get_mut(id) {
            connection.last_activity = Instant::now();
        }
    }

    pub async fn get_connection(&self, id: &ConnectionId) -> Option<ConnectionInfo> {
        let connections = self.connections.read().await;
        connections.get(id).cloned()
    }

    pub async fn remove_connection(&self, id: &ConnectionId) {
        let mut connections = self.connections.write().await;
        connections.remove(id);
    }

    pub async fn connection_count(&self) -> usize {
        let connections = self.connections.read().await;
        connections.len()
    }

    pub async fn get_connections_by_type(&self, stream_type: StreamType) -> Vec<ConnectionInfo> {
        let connections = self.connections.read().await;
        connections
            .values()
            .filter(|c| c.stream_type == stream_type)
            .cloned()
            .collect()
    }

    pub async fn cleanup_expired(&self) -> usize {
        let mut connections = self.connections.write().await;
        let mut expired_ids = Vec::new();

        for (id, connection) in connections.iter() {
            if connection.is_expired(self.connection_timeout) {
                expired_ids.push(id.clone());
            }
        }

        let count = expired_ids.len();
        for id in expired_ids {
            connections.remove(&id);
        }

        count
    }

    pub async fn get_all_connections(&self) -> Vec<ConnectionInfo> {
        let connections = self.connections.read().await;
        connections.values().cloned().collect()
    }

    pub async fn get_active_connections(&self) -> Vec<ConnectionInfo> {
        let connections = self.connections.read().await;
        connections
            .values()
            .filter(|c| c.state == ConnectionState::Connected)
            .cloned()
            .collect()
    }
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::with_default_timeout()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_connection_lifecycle() {
        let manager = ConnectionManager::with_default_timeout();

        // Register connection
        let id = manager.register_connection(StreamType::Sse).await;
        assert_eq!(manager.connection_count().await, 1);

        // Update state
        manager.update_state(&id, ConnectionState::Connected).await;
        let connection = manager.get_connection(&id).await;
        assert!(connection.is_some());
        assert_eq!(connection.unwrap().state, ConnectionState::Connected);

        // Update activity
        manager.update_activity(&id).await;

        // Remove connection
        manager.remove_connection(&id).await;
        assert_eq!(manager.connection_count().await, 0);
    }

    #[tokio::test]
    async fn test_connection_cleanup() {
        let manager = ConnectionManager::new(Duration::from_millis(100));

        // Register connection
        let id = manager.register_connection(StreamType::WebSocket).await;
        manager.update_state(&id, ConnectionState::Connected).await;

        // Wait for expiration
        tokio::time::sleep(Duration::from_millis(150)).await;

        // Cleanup expired
        let cleaned = manager.cleanup_expired().await;
        assert_eq!(cleaned, 1);
        assert_eq!(manager.connection_count().await, 0);
    }

    #[tokio::test]
    async fn test_connection_filtering() {
        let manager = ConnectionManager::with_default_timeout();

        // Register different types
        let sse_id = manager.register_connection(StreamType::Sse).await;
        let ws_id = manager.register_connection(StreamType::WebSocket).await;

        manager.update_state(&sse_id, ConnectionState::Connected).await;
        manager.update_state(&ws_id, ConnectionState::Connected).await;

        // Filter by type
        let sse_connections = manager.get_connections_by_type(StreamType::Sse).await;
        let ws_connections = manager.get_connections_by_type(StreamType::WebSocket).await;

        assert_eq!(sse_connections.len(), 1);
        assert_eq!(ws_connections.len(), 1);
    }
}
