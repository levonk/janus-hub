use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StreamType {
    #[serde(rename = "sse")]
    Sse,
    #[serde(rename = "websocket")]
    WebSocket,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamingConfig {
    pub enabled: bool,
    pub sse: SseConfig,
    pub websocket: WebSocketConfig,
    pub backpressure: BackpressureSettings,
    pub timeouts: TimeoutSettings,
    pub limits: ConnectionLimits,
}

impl Default for StreamingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            sse: SseConfig::default(),
            websocket: WebSocketConfig::default(),
            backpressure: BackpressureSettings::default(),
            timeouts: TimeoutSettings::default(),
            limits: ConnectionLimits::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SseConfig {
    pub enabled: bool,
    pub keep_alive_interval: u64, // seconds
    pub retry_interval: u32,      // milliseconds
    pub cors_enabled: bool,
}

impl Default for SseConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            keep_alive_interval: 15,
            retry_interval: 3000,
            cors_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSocketConfig {
    pub enabled: bool,
    pub max_message_size: usize, // bytes
    pub ping_interval: u64,      // seconds
    pub ping_timeout: u64,       // seconds
    pub subprotocols: Vec<String>,
}

impl Default for WebSocketConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_message_size: 1_048_576, // 1MB
            ping_interval: 30,
            ping_timeout: 60,
            subprotocols: vec!["janus-hub-v1".to_string()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackpressureSettings {
    pub max_buffer_size: usize,
    pub high_water_mark: usize,
    pub low_water_mark: usize,
    pub backpressure_threshold: f64,
}

impl Default for BackpressureSettings {
    fn default() -> Self {
        Self {
            max_buffer_size: 10_000,
            high_water_mark: 7_500,
            low_water_mark: 2_500,
            backpressure_threshold: 0.8,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeoutSettings {
    pub connection_timeout: u64, // seconds
    pub idle_timeout: u64,       // seconds
    pub write_timeout: u64,      // seconds
}

impl Default for TimeoutSettings {
    fn default() -> Self {
        Self {
            connection_timeout: 300, // 5 minutes
            idle_timeout: 300,      // 5 minutes
            write_timeout: 30,      // 30 seconds
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionLimits {
    pub max_connections: usize,
    pub max_connections_per_ip: usize,
    pub max_message_rate: u64, // messages per second
}

impl Default for ConnectionLimits {
    fn default() -> Self {
        Self {
            max_connections: 1000,
            max_connections_per_ip: 10,
            max_message_rate: 100,
        }
    }
}

impl StreamingConfig {
    pub fn from_yaml(yaml_content: &str) -> Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(yaml_content)
    }

    pub fn to_yaml(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }

    pub fn keep_alive_interval(&self) -> Duration {
        Duration::from_secs(self.sse.keep_alive_interval)
    }

    pub fn retry_interval(&self) -> Duration {
        Duration::from_millis(self.sse.retry_interval as u64)
    }

    pub fn connection_timeout(&self) -> Duration {
        Duration::from_secs(self.timeouts.connection_timeout)
    }

    pub fn idle_timeout(&self) -> Duration {
        Duration::from_secs(self.timeouts.idle_timeout)
    }

    pub fn write_timeout(&self) -> Duration {
        Duration::from_secs(self.timeouts.write_timeout)
    }

    pub fn ping_interval(&self) -> Duration {
        Duration::from_secs(self.websocket.ping_interval)
    }

    pub fn ping_timeout(&self) -> Duration {
        Duration::from_secs(self.websocket.ping_timeout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = StreamingConfig::default();
        assert!(config.enabled);
        assert!(config.sse.enabled);
        assert!(config.websocket.enabled);
    }

    #[test]
    fn test_config_serialization() {
        let config = StreamingConfig::default();
        let yaml = config.to_yaml().unwrap();
        let deserialized: StreamingConfig = StreamingConfig::from_yaml(&yaml).unwrap();
        assert_eq!(config.enabled, deserialized.enabled);
    }

    #[test]
    fn test_duration_conversions() {
        let config = StreamingConfig::default();
        assert_eq!(config.keep_alive_interval(), Duration::from_secs(15));
        assert_eq!(config.retry_interval(), Duration::from_millis(3000));
        assert_eq!(config.connection_timeout(), Duration::from_secs(300));
    }

    #[test]
    fn test_stream_type_serialization() {
        let sse = StreamType::Sse;
        let yaml = serde_yaml::to_string(&sse).unwrap();
        let deserialized: StreamType = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(sse, deserialized);
    }
}
