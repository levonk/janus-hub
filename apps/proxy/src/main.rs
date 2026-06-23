use std::time::Duration;
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tower_http::timeout::TimeoutLayer;
use tracing::{info, Level};
use tracing_subscriber;

use janus_proxy::{create_app, ProxyConfig, request_interceptor, response_interceptor};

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

    // Build our application with routes
    let app = create_app()
        .layer(TimeoutLayer::new(timeout))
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
    info!("🔮 GraphQL Playground available at http://{}/graphql", bind_address);
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

