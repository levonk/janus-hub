use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct StreamingMetrics {
    total_connections: Arc<AtomicU64>,
    active_connections: Arc<AtomicU64>,
    total_messages_sent: Arc<AtomicU64>,
    total_messages_received: Arc<AtomicU64>,
    total_bytes_sent: Arc<AtomicU64>,
    total_bytes_received: Arc<AtomicU64>,
    total_errors: Arc<AtomicU64>,
    start_time: Instant,
}

impl StreamingMetrics {
    pub fn new() -> Self {
        Self {
            total_connections: Arc::new(AtomicU64::new(0)),
            active_connections: Arc::new(AtomicU64::new(0)),
            total_messages_sent: Arc::new(AtomicU64::new(0)),
            total_messages_received: Arc::new(AtomicU64::new(0)),
            total_bytes_sent: Arc::new(AtomicU64::new(0)),
            total_bytes_received: Arc::new(AtomicU64::new(0)),
            total_errors: Arc::new(AtomicU64::new(0)),
            start_time: Instant::now(),
        }
    }

    pub fn increment_total_connections(&self) {
        self.total_connections.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_active_connections(&self) {
        self.active_connections.fetch_add(1, Ordering::Relaxed);
    }

    pub fn decrement_active_connections(&self) {
        self.active_connections.fetch_sub(1, Ordering::Relaxed);
    }

    pub fn increment_messages_sent(&self, count: u64) {
        self.total_messages_sent.fetch_add(count, Ordering::Relaxed);
    }

    pub fn increment_messages_received(&self, count: u64) {
        self.total_messages_received.fetch_add(count, Ordering::Relaxed);
    }

    pub fn increment_bytes_sent(&self, bytes: u64) {
        self.total_bytes_sent.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn increment_bytes_received(&self, bytes: u64) {
        self.total_bytes_received.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn increment_errors(&self) {
        self.total_errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn total_connections(&self) -> u64 {
        self.total_connections.load(Ordering::Relaxed)
    }

    pub fn active_connections(&self) -> u64 {
        self.active_connections.load(Ordering::Relaxed)
    }

    pub fn total_messages_sent(&self) -> u64 {
        self.total_messages_sent.load(Ordering::Relaxed)
    }

    pub fn total_messages_received(&self) -> u64 {
        self.total_messages_received.load(Ordering::Relaxed)
    }

    pub fn total_bytes_sent(&self) -> u64 {
        self.total_bytes_sent.load(Ordering::Relaxed)
    }

    pub fn total_bytes_received(&self) -> u64 {
        self.total_bytes_received.load(Ordering::Relaxed)
    }

    pub fn total_errors(&self) -> u64 {
        self.total_errors.load(Ordering::Relaxed)
    }

    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }

    pub fn to_prometheus(&self) -> String {
        let uptime_secs = self.uptime().as_secs();
        
        format!(
            "# HELP streaming_total_connections Total number of streaming connections\n\
             # TYPE streaming_total_connections counter\n\
             streaming_total_connections {}\n\
             # HELP streaming_active_connections Current number of active streaming connections\n\
             # TYPE streaming_active_connections gauge\n\
             streaming_active_connections {}\n\
             # HELP streaming_messages_sent_total Total number of messages sent\n\
             # TYPE streaming_messages_sent_total counter\n\
             streaming_messages_sent_total {}\n\
             # HELP streaming_messages_received_total Total number of messages received\n\
             # TYPE streaming_messages_received_total counter\n\
             streaming_messages_received_total {}\n\
             # HELP streaming_bytes_sent_total Total bytes sent\n\
             # TYPE streaming_bytes_sent_total counter\n\
             streaming_bytes_sent_total {}\n\
             # HELP streaming_bytes_received_total Total bytes received\n\
             # TYPE streaming_bytes_received_total counter\n\
             streaming_bytes_received_total {}\n\
             # HELP streaming_errors_total Total number of streaming errors\n\
             # TYPE streaming_errors_total counter\n\
             streaming_errors_total {}\n\
             # HELP streaming_uptime_seconds Uptime of the streaming service\n\
             # TYPE streaming_uptime_seconds gauge\n\
             streaming_uptime_seconds {}\n",
            self.total_connections(),
            self.active_connections(),
            self.total_messages_sent(),
            self.total_messages_received(),
            self.total_bytes_sent(),
            self.total_bytes_received(),
            self.total_errors(),
            uptime_secs
        )
    }
}

impl Default for StreamingMetrics {
    fn default() -> Self {
        Self::new()
    }
}

pub struct MetricsCollector {
    metrics: Arc<StreamingMetrics>,
}

impl MetricsCollector {
    pub fn new(metrics: Arc<StreamingMetrics>) -> Self {
        Self { metrics }
    }

    pub fn record_connection(&self) {
        self.metrics.increment_total_connections();
        self.metrics.increment_active_connections();
    }

    pub fn record_disconnection(&self) {
        self.metrics.decrement_active_connections();
    }

    pub fn record_message_sent(&self, bytes: u64) {
        self.metrics.increment_messages_sent(1);
        self.metrics.increment_bytes_sent(bytes);
    }

    pub fn record_message_received(&self, bytes: u64) {
        self.metrics.increment_messages_received(1);
        self.metrics.increment_bytes_received(bytes);
    }

    pub fn record_error(&self) {
        self.metrics.increment_errors();
    }

    pub fn get_metrics(&self) -> &StreamingMetrics {
        &self.metrics
    }
}