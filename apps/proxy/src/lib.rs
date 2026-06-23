use axum::{
    routing::{get, post, put, delete, patch},
    Router,
};

pub mod config;
pub mod middleware;
pub mod handlers;
pub mod transform;
pub mod error;

pub use handlers::{health_check, metrics_handler};

pub use config::ProxyConfig;
pub use middleware::{request_interceptor, response_interceptor};

pub fn create_app() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .route("/metrics", get(metrics_handler))
        .route("/graphql", get(graphql_playground).post(graphql_handler))
        .route("/proxy", get(proxy_handler).post(proxy_handler).put(proxy_handler).delete(proxy_handler).patch(proxy_handler))
}

#[allow(dead_code)]
async fn root() -> &'static str {
    "Janus-Hub AI Operations Platform - Inference Proxy Service with GraphQL API"
}

#[allow(dead_code)]
async fn graphql_playground() -> &'static str {
    "GraphQL Playground - to be implemented with async-graphql"
}

#[allow(dead_code)]
async fn graphql_handler() -> &'static str {
    "GraphQL endpoint - to be implemented with async-graphql"
}

#[allow(dead_code)]
async fn proxy_handler() -> Result<&'static str, error::ProxyError> {
    Ok("Proxy endpoint - to be implemented with streaming support")
}
