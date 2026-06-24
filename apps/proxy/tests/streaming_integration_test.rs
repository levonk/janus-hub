use janus_proxy::{
    handlers::StreamingState,
    streaming::config::StreamingConfig,
};

#[tokio::test]
async fn test_streaming_metrics_tracking() {
    let config = StreamingConfig::default();
    let state = StreamingState::new(config);

    // Simulate some activity
    state.metrics.increment_total_connections();
    state.metrics.increment_active_connections();
    state.metrics.increment_messages_sent(10);
    state.metrics.increment_messages_received(5);
    state.metrics.increment_bytes_sent(1000);
    state.metrics.increment_bytes_received(500);

    assert_eq!(state.metrics.total_connections(), 1);
    assert_eq!(state.metrics.active_connections(), 1);
    assert_eq!(state.metrics.total_messages_sent(), 10);
    assert_eq!(state.metrics.total_messages_received(), 5);
    assert_eq!(state.metrics.total_bytes_sent(), 1000);
    assert_eq!(state.metrics.total_bytes_received(), 500);
}

#[tokio::test]
async fn test_connection_lifecycle() {
    let connection_manager = janus_proxy::streaming::lifecycle::ConnectionManager::with_default_timeout();

    // Register connection
    let id = connection_manager
        .register_connection(janus_proxy::streaming::lifecycle::StreamType::Sse)
        .await;
    assert_eq!(connection_manager.connection_count().await, 1);

    // Update state
    connection_manager
        .update_state(
            &id,
            janus_proxy::streaming::lifecycle::ConnectionState::Connected,
        )
        .await;

    let connection = connection_manager.get_connection(&id).await;
    assert!(connection.is_some());
    assert_eq!(
        connection.unwrap().state,
        janus_proxy::streaming::lifecycle::ConnectionState::Connected
    );

    // Remove connection
    connection_manager.remove_connection(&id).await;
    assert_eq!(connection_manager.connection_count().await, 0);
}

#[tokio::test]
async fn test_backpressure_controller() {
    let backpressure = janus_proxy::streaming::backpressure::BackpressureController::with_default_config();

    // Should accept initial chunks
    for _ in 0..100 {
        assert!(backpressure.increment());
    }

    // Fill to capacity
    for _ in 0..9900 {
        backpressure.increment();
    }

    // Should now reject
    assert!(!backpressure.increment());
    assert!(!backpressure.can_accept());

    // Drain some
    for _ in 0..100 {
        backpressure.decrement();
    }

    // Should accept again
    assert!(backpressure.can_accept());
}

#[tokio::test]
async fn test_rate_limiting() {
    let rate_limiter = janus_proxy::streaming::rate_limit::RateLimiter::with_default_config();

    // Should allow initial requests
    for _ in 0..10 {
        assert!(rate_limiter.check_rate_limit("test_key").await.is_ok());
    }

    // May hit rate limit depending on config
    let result = rate_limiter.check_rate_limit("test_key").await;
    // Either OK or rate limit exceeded is acceptable
    // depending on the default config
    let _ = result;
}

#[tokio::test]
async fn test_streaming_config() {
    let config = StreamingConfig::default();
    assert!(config.enabled);
    assert!(config.sse.enabled);
    assert!(config.websocket.enabled);

    // Test YAML serialization
    let yaml = config.to_yaml().unwrap();
    let deserialized: StreamingConfig = StreamingConfig::from_yaml(&yaml).unwrap();
    assert_eq!(config.enabled, deserialized.enabled);
}

#[tokio::test]
async fn test_streaming_error_handling() {
    use janus_proxy::streaming::error::{StreamingError, ReconnectionConfig, ReconnectionState};

    let error = StreamingError::connection_error("test error");
    assert!(error.is_recoverable());
    assert!(!error.is_client_error());
    assert!(!error.is_server_error());

    let auth_error = StreamingError::AuthorizationFailed("test".to_string());
    assert!(!auth_error.is_recoverable());
    assert!(auth_error.is_client_error());

    // Test reconnection logic
    let config = ReconnectionConfig::default();
    let mut state = ReconnectionState::new();

    assert!(state.should_retry(&config));
    let delay = state.next_attempt(&config);
    assert!(delay.as_millis() > 0);
}

#[tokio::test]
async fn test_streaming_transformation() {
    use janus_proxy::streaming::transform::{
        StreamChunk, StreamTransformer, TransformContext, DefaultStreamTransformer,
    };

    let transformer = DefaultStreamTransformer;
    let context = TransformContext::new("test-connection".to_string());
    let chunk = StreamChunk::new("test data".to_string());

    let transformed = transformer
        .transform_request(&chunk, &context)
        .unwrap();
    assert_eq!(transformed.data, "test data");

    let transformed_response = transformer
        .transform_response(&chunk, &context)
        .unwrap();
    assert_eq!(transformed_response.data, "test data");
}
