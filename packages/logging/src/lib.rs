pub mod logger;
pub mod formats;
pub mod backends;
pub mod config;
pub mod rotation;
pub mod error;
pub mod aggregation;
pub mod error_tracking;
pub mod plugin;

#[cfg(test)]
mod tests;

pub use logger::{Logger, LogLevel};
pub use config::LoggingConfig;
pub use error::{LogError, LogResult};
pub use aggregation::{AggregationHook, AggregationManager};
pub use error_tracking::{ErrorTracker, ErrorTrackingManager, PiiRedactor};
pub use plugin::{LoggingPlugin, LoggingPluginFactory};
