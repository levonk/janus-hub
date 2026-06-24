use thiserror::Error;

#[derive(Error, Debug)]
pub enum StreamingError {
    #[error("Connection limit reached: {0}")]
    ConnectionLimitReached(String),
    
    #[error("Rate limit exceeded: {0}")]
    RateLimitExceeded(String),
    
    #[error("Backpressure active: {0}")]
    BackpressureActive(String),
    
    #[error("Connection error: {0}")]
    ConnectionError(String),
    
    #[error("Transformation error: {0}")]
    TransformationError(String),
    
    #[error("Protocol error: {0}")]
    ProtocolError(String),
    
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
    
    #[error("Authentication required")]
    AuthenticationRequired,
    
    #[error("Authorization failed: {0}")]
    AuthorizationFailed(String),
    
    #[error("Timeout error: {0}")]
    TimeoutError(String),
    
    #[error("Invalid message: {0}")]
    InvalidMessage(String),
}

impl StreamingError {
    pub fn connection_limit_reached(details: &str) -> Self {
        Self::ConnectionLimitReached(details.to_string())
    }
    
    pub fn rate_limit_exceeded(details: &str) -> Self {
        Self::RateLimitExceeded(details.to_string())
    }
    
    pub fn backpressure_active(details: &str) -> Self {
        Self::BackpressureActive(details.to_string())
    }
    
    pub fn connection_error(details: &str) -> Self {
        Self::ConnectionError(details.to_string())
    }
    
    pub fn transformation_error(details: &str) -> Self {
        Self::TransformationError(details.to_string())
    }
    
    pub fn protocol_error(details: &str) -> Self {
        Self::ProtocolError(details.to_string())
    }
    
    pub fn configuration_error(details: &str) -> Self {
        Self::ConfigurationError(details.to_string())
    }
    
    pub fn timeout_error(details: &str) -> Self {
        Self::TimeoutError(details.to_string())
    }
    
    pub fn invalid_message(details: &str) -> Self {
        Self::InvalidMessage(details.to_string())
    }

    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            StreamingError::ConnectionError(_)
                | StreamingError::TimeoutError(_)
        )
    }

    pub fn is_client_error(&self) -> bool {
        matches!(
            self,
            StreamingError::InvalidMessage(_)
                | StreamingError::AuthenticationRequired
                | StreamingError::AuthorizationFailed(_)
                | StreamingError::RateLimitExceeded(_)
        )
    }

    pub fn is_server_error(&self) -> bool {
        matches!(
            self,
            StreamingError::ProtocolError(_)
                | StreamingError::TransformationError(_)
                | StreamingError::BackpressureActive(_)
                | StreamingError::ConnectionLimitReached(_)
                | StreamingError::ConfigurationError(_)
        )
    }
}

#[derive(Debug, Clone)]
pub struct ReconnectionConfig {
    pub max_attempts: u32,
    pub initial_delay: std::time::Duration,
    pub max_delay: std::time::Duration,
    pub backoff_multiplier: f64,
}

impl Default for ReconnectionConfig {
    fn default() -> Self {
        Self {
            max_attempts: 5,
            initial_delay: std::time::Duration::from_millis(1000),
            max_delay: std::time::Duration::from_secs(30),
            backoff_multiplier: 2.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ReconnectionState {
    pub attempt: u32,
    pub current_delay: std::time::Duration,
    pub last_error: Option<String>,
}

impl ReconnectionState {
    pub fn new() -> Self {
        Self {
            attempt: 0,
            current_delay: std::time::Duration::from_millis(0),
            last_error: None,
        }
    }

    pub fn should_retry(&self, config: &ReconnectionConfig) -> bool {
        self.attempt < config.max_attempts
    }

    pub fn next_attempt(&mut self, config: &ReconnectionConfig) -> std::time::Duration {
        self.attempt += 1;

        if self.attempt == 1 {
            self.current_delay = config.initial_delay;
        } else {
            let new_delay = self.current_delay.as_millis() as f64 * config.backoff_multiplier;
            let new_delay = std::cmp::min(
                new_delay as u64,
                config.max_delay.as_millis() as u64,
            );
            self.current_delay = std::time::Duration::from_millis(new_delay);
        }

        self.current_delay
    }

    pub fn record_error(&mut self, error: String) {
        self.last_error = Some(error);
    }

    pub fn reset(&mut self) {
        self.attempt = 0;
        self.current_delay = std::time::Duration::from_millis(0);
        self.last_error = None;
    }
}

impl Default for ReconnectionState {
    fn default() -> Self {
        Self::new()
    }
}