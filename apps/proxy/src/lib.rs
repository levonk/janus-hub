use axum::{
    routing::get,
    Router,
};

pub mod config;
pub mod middleware;
pub mod handlers;
pub mod transform;
pub mod error;
pub mod streaming;
pub mod graphql;

pub use handlers::{health_check, metrics_handler, StreamingState};

pub use config::ProxyConfig;
pub use middleware::{request_interceptor, response_interceptor};
pub use graphql::{build_schema, GraphQLContext, JanusSchema};

pub fn create_app() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .route("/metrics", get(metrics_handler))
}

#[allow(dead_code)]
async fn root() -> &'static str {
    "Janus-Hub AI Operations Platform - Inference Proxy Service"
}
