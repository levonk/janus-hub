use std::time::Duration;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tower_http::timeout::TimeoutLayer;
use tracing::{info, Level};
use tracing_subscriber;
use axum::extract::Extension;
use axum::http::HeaderMap;
use axum::response::{Html, IntoResponse};

use janus_proxy::{create_app, ProxyConfig, request_interceptor, response_interceptor, build_schema};
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use async_graphql::http::GraphiQLSource;

// Simple rate limiter using in-memory storage
#[derive(Clone)]
struct RateLimiter {
    requests: Arc<RwLock<HashMap<String, u32>>>,
    max_requests: u32,
}

impl RateLimiter {
    fn new(max_requests: u32) -> Self {
        Self {
            requests: Arc::new(RwLock::new(HashMap::new())),
            max_requests,
        }
    }

    async fn check_rate_limit(&self, client_ip: &str) -> bool {
        let mut requests = self.requests.write().await;
        let count = requests.entry(client_ip.to_string()).or_insert(0);
        *count += 1;
        *count <= self.max_requests
    }
}

async fn graphql_handler(
    Extension(schema): Extension<janus_proxy::JanusSchema>,
    Extension(rate_limiter): Extension<Arc<RateLimiter>>,
    headers: HeaderMap,
    req: GraphQLRequest,
) -> GraphQLResponse {
    // Simple rate limiting based on client IP
    let client_ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .split(',')
        .next()
        .unwrap_or("unknown")
        .trim();

    if !rate_limiter.check_rate_limit(client_ip).await {
        let mut error_response = async_graphql::Response::default();
        error_response.errors.push(async_graphql::ServerError::new("Rate limit exceeded. Please try again later.", None).into());
        return GraphQLResponse::from(error_response);
    }

    schema.execute(req.into_inner()).await.into()
}

async fn graphql_playground() -> impl IntoResponse {
    Html(
        GraphiQLSource::build()
            .endpoint("/graphql")
            .finish(),
    )
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load configuration
    let config = ProxyConfig::from_file("config/proxy.yaml")
        .unwrap_or_else(|_| ProxyConfig::default());

    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("🚀 Starting Janus-Hub Proxy Service");
    info!("📡 Server will listen on {}:{}", config.server.host, config.server.port);

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Configure timeout from config
    let timeout = Duration::from_secs(config.server.timeout_seconds);

    // Build GraphQL schema
    let schema = build_schema();

    // Create rate limiter (100 requests per minute per IP)
    let rate_limiter = Arc::new(RateLimiter::new(100));

    // Build our application with routes
    let app = create_app()
        .route("/graphql", axum::routing::post(graphql_handler))
        .route("/graphql/playground", axum::routing::get(graphql_playground))
        .layer(Extension(schema))
        .layer(Extension(rate_limiter))
        .layer(TimeoutLayer::with_status_code(axum::http::StatusCode::REQUEST_TIMEOUT, timeout))
        .layer(cors)
        .layer(axum::middleware::from_fn(
            request_interceptor,
        ))
        .layer(axum::middleware::from_fn(
            response_interceptor,
        ));

    // Run the server
    let bind_address = format!("{}:{}", config.server.host, config.server.port);
    let listener = TcpListener::bind(&bind_address).await?;
    info!("📡 Server listening on http://{}", bind_address);
    info!("🔮 GraphQL endpoint available at http://{}/graphql", bind_address);
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

