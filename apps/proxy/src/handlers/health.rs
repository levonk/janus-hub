use axum::{Json, http::StatusCode};
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::info;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
    pub timestamp: u64,
}

pub async fn health_check() -> (StatusCode, Json<HealthResponse>) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let response = HealthResponse {
        status: "healthy".to_string(),
        service: "janus-proxy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp,
    };

    info!("Health check requested - status: {}", response.status);
    (StatusCode::OK, Json(response))
}
