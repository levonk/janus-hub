use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum LogLevel {
    Trace = 0,
    Debug = 1,
    Info = 2,
    Warn = 3,
    Error = 4,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogLevel::Trace => write!(f, "TRACE"),
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
        }
    }
}

impl std::str::FromStr for LogLevel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "TRACE" => Ok(LogLevel::Trace),
            "DEBUG" => Ok(LogLevel::Debug),
            "INFO" => Ok(LogLevel::Info),
            "WARN" => Ok(LogLevel::Warn),
            "ERROR" => Ok(LogLevel::Error),
            _ => Err(format!("Invalid log level: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub message: String,
    pub context: HashMap<String, String>,
    pub module: Option<String>,
    pub request_id: Option<String>,
    pub user_id: Option<String>,
}

#[async_trait]
pub trait Logger: Send + Sync {
    async fn log(&self, entry: LogEntry) -> crate::LogResult<()>;

    async fn debug(&self, message: &str, context: Option<HashMap<String, String>>) -> crate::LogResult<()> {
        self.log(LogEntry {
            timestamp: Utc::now(),
            level: LogLevel::Debug,
            message: message.to_string(),
            context: context.unwrap_or_default(),
            module: None,
            request_id: None,
            user_id: None,
        })
        .await
    }

    async fn info(&self, message: &str, context: Option<HashMap<String, String>>) -> crate::LogResult<()> {
        self.log(LogEntry {
            timestamp: Utc::now(),
            level: LogLevel::Info,
            message: message.to_string(),
            context: context.unwrap_or_default(),
            module: None,
            request_id: None,
            user_id: None,
        })
        .await
    }

    async fn warn(&self, message: &str, context: Option<HashMap<String, String>>) -> crate::LogResult<()> {
        self.log(LogEntry {
            timestamp: Utc::now(),
            level: LogLevel::Warn,
            message: message.to_string(),
            context: context.unwrap_or_default(),
            module: None,
            request_id: None,
            user_id: None,
        })
        .await
    }

    async fn error(&self, message: &str, context: Option<HashMap<String, String>>) -> crate::LogResult<()> {
        self.log(LogEntry {
            timestamp: Utc::now(),
            level: LogLevel::Error,
            message: message.to_string(),
            context: context.unwrap_or_default(),
            module: None,
            request_id: None,
            user_id: None,
        })
        .await
    }

    async fn trace(&self, message: &str, context: Option<HashMap<String, String>>) -> crate::LogResult<()> {
        self.log(LogEntry {
            timestamp: Utc::now(),
            level: LogLevel::Trace,
            message: message.to_string(),
            context: context.unwrap_or_default(),
            module: None,
            request_id: None,
            user_id: None,
        })
        .await
    }

    fn set_level(&mut self, level: LogLevel);
    fn get_level(&self) -> LogLevel;
}
