use axum::{http::StatusCode, response::IntoResponse};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tracing::info;

#[derive(Clone)]
pub struct Metrics {
    pub total_requests: Arc<AtomicU64>,
    pub successful_requests: Arc<AtomicU64>,
    pub failed_requests: Arc<AtomicU64>,
    pub total_latency_ms: Arc<AtomicU64>,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            total_requests: Arc::new(AtomicU64::new(0)),
            successful_requests: Arc::new(AtomicU64::new(0)),
            failed_requests: Arc::new(AtomicU64::new(0)),
            total_latency_ms: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn record_request(&self, success: bool, latency: Duration) {
        self.total_requests.fetch_add(1, Ordering::Relaxed);
        if success {
            self.successful_requests.fetch_add(1, Ordering::Relaxed);
        } else {
            self.failed_requests.fetch_add(1, Ordering::Relaxed);
        }
        self.total_latency_ms
            .fetch_add(latency.as_millis() as u64, Ordering::Relaxed);
    }

    pub fn get_prometheus_metrics(&self) -> String {
        let total = self.total_requests.load(Ordering::Relaxed);
        let success = self.successful_requests.load(Ordering::Relaxed);
        let failed = self.failed_requests.load(Ordering::Relaxed);
        let total_latency = self.total_latency_ms.load(Ordering::Relaxed);
        let avg_latency = if total > 0 {
            total_latency / total
        } else {
            0
        };

        format!(
            r#"# HELP janus_proxy_total_requests Total number of requests
# TYPE janus_proxy_total_requests counter
janus_proxy_total_requests {}

# HELP janus_proxy_successful_requests Number of successful requests
# TYPE janus_proxy_successful_requests counter
janus_proxy_successful_requests {}

# HELP janus_proxy_failed_requests Number of failed requests
# TYPE janus_proxy_failed_requests counter
janus_proxy_failed_requests {}

# HELP janus_proxy_avg_latency_ms Average request latency in milliseconds
# TYPE janus_proxy_avg_latency_ms gauge
janus_proxy_avg_latency_ms {}
"#,
            total, success, failed, avg_latency
        )
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

pub async fn metrics_handler() -> impl IntoResponse {
    info!("Metrics endpoint requested");
    
    // In a real implementation, this would use a shared metrics instance
    // For now, we'll create a temporary one to demonstrate the format
    let metrics = Metrics::new();
    let prometheus_output = metrics.get_prometheus_metrics();
    
    (StatusCode::OK, prometheus_output)
}
