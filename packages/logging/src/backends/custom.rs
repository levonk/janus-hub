use crate::error::LogResult;
use crate::logger::{Logger, LogLevel, LogEntry};
use async_trait::async_trait;

/// Trait for custom logging backends
#[async_trait]
pub trait CustomLogHandler: Send + Sync {
    async fn handle_log(&self, entry: &LogEntry) -> LogResult<()>;
}

/// Custom backend that wraps a user-provided handler
pub struct CustomBackend {
    log_level: LogLevel,
    handler: Box<dyn CustomLogHandler>,
}

impl CustomBackend {
    pub fn new(log_level: LogLevel, handler: Box<dyn CustomLogHandler>) -> Self {
        Self {
            log_level,
            handler,
        }
    }
}

#[async_trait]
impl Logger for CustomBackend {
    async fn log(&self, entry: LogEntry) -> LogResult<()> {
        if entry.level >= self.log_level {
            self.handler.handle_log(&entry).await?;
        }
        Ok(())
    }

    fn set_level(&mut self, level: LogLevel) {
        self.log_level = level;
    }

    fn get_level(&self) -> LogLevel {
        self.log_level
    }
}
