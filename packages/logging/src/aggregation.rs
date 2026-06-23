use crate::error::LogResult;
use crate::logger::LogEntry;
use async_trait::async_trait;

/// Trait for log aggregation hooks
#[async_trait]
pub trait AggregationHook: Send + Sync {
    async fn on_log(&self, entry: &LogEntry) -> LogResult<()>;
}

/// Hook for sending logs to external aggregation services
pub struct AggregationManager {
    hooks: Vec<Box<dyn AggregationHook>>,
}

impl AggregationManager {
    pub fn new() -> Self {
        Self {
            hooks: Vec::new(),
        }
    }

    pub fn add_hook(&mut self, hook: Box<dyn AggregationHook>) {
        self.hooks.push(hook);
    }

    pub async fn process_log(&self, entry: &LogEntry) -> LogResult<()> {
        for hook in &self.hooks {
            if let Err(e) = hook.on_log(entry).await {
                // Log hook errors but don't fail the entire logging operation
                eprintln!("Aggregation hook error: {}", e);
            }
        }
        Ok(())
    }
}

impl Default for AggregationManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Example hook for sending logs to a webhook
pub struct WebhookHook {
    webhook_url: String,
}

impl WebhookHook {
    pub fn new(webhook_url: String) -> Self {
        Self { webhook_url }
    }
}

#[async_trait]
impl AggregationHook for WebhookHook {
    async fn on_log(&self, entry: &LogEntry) -> LogResult<()> {
        // In a real implementation, this would send the log entry to the webhook
        // For now, we'll just simulate it
        let _ = entry; // Use entry to avoid unused warning
        let _ = &self.webhook_url;
        Ok(())
    }
}

/// Example hook for performance metrics collection
pub struct MetricsHook;

impl MetricsHook {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl AggregationHook for MetricsHook {
    async fn on_log(&self, entry: &LogEntry) -> LogResult<()> {
        // In a real implementation, this would collect metrics
        let _ = entry; // Use entry to avoid unused warning
        Ok(())
    }
}
