use std::sync::Arc;

use crate::streaming::{
    config::StreamingConfig,
    lifecycle::ConnectionManager,
    metrics::StreamingMetrics,
    rate_limit::RateLimiter,
};

#[derive(Clone)]
pub struct StreamingState {
    pub config: StreamingConfig,
    pub connection_manager: Arc<ConnectionManager>,
    pub metrics: Arc<StreamingMetrics>,
    pub rate_limiter: Arc<RateLimiter>,
}

impl StreamingState {
    pub fn new(config: StreamingConfig) -> Self {
        let connection_manager = Arc::new(ConnectionManager::new(config.connection_timeout()));
        let metrics = Arc::new(StreamingMetrics::new());
        let rate_limiter = Arc::new(RateLimiter::with_default_config());

        Self {
            config,
            connection_manager,
            metrics,
            rate_limiter,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_streaming_state_creation() {
        let config = StreamingConfig::default();
        let state = StreamingState::new(config);
        assert_eq!(state.metrics.total_connections(), 0);
    }
}
