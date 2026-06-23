use sqlx::{sqlite::{SqlitePoolOptions, SqliteConnectOptions}, Pool, Sqlite, Row};
use tracing::{info, error};
use anyhow::Result;
use std::str::FromStr;

pub type DbPool = Pool<Sqlite>;

/// Database configuration options
#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub database_url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub connect_timeout: u64,
    pub idle_timeout: u64,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            database_url: "sqlite:./janus-hub.db".to_string(),
            max_connections: 10,
            min_connections: 1,
            connect_timeout: 30,
            idle_timeout: 600,
        }
    }
}

/// Initialize SQLite database connection pool with configuration
pub async fn create_pool_with_config(config: &DatabaseConfig) -> Result<DbPool> {
    info!("Creating database connection pool for: {}", config.database_url);
    
    let options = SqliteConnectOptions::from_str(&config.database_url)?
        .create_if_missing(true)
        .busy_timeout(std::time::Duration::from_secs(config.connect_timeout));
    
    let pool = SqlitePoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .idle_timeout(std::time::Duration::from_secs(config.idle_timeout))
        .connect_with(options)
        .await
        .map_err(|e| {
            error!("Failed to create database pool: {}", e);
            anyhow::anyhow!("Database connection failed: {}", e)
        })?;
    
    info!("Database connection pool created successfully with max_connections={}", config.max_connections);
    Ok(pool)
}

/// Initialize SQLite database connection pool with default configuration
pub async fn create_pool(database_url: &str) -> Result<DbPool> {
    let config = DatabaseConfig {
        database_url: database_url.to_string(),
        ..Default::default()
    };
    create_pool_with_config(&config).await
}

/// Run database health check
pub async fn health_check(pool: &DbPool) -> Result<bool> {
    sqlx::query("SELECT 1")
        .fetch_one(pool)
        .await
        .map(|_| true)
        .map_err(|e| {
            error!("Database health check failed: {}", e);
            anyhow::anyhow!("Health check failed: {}", e)
        })
}

/// Get current pool statistics
pub async fn pool_stats(pool: &DbPool) -> PoolStats {
    PoolStats {
        size: pool.size(),
        idle: pool.num_idle() as u32,
    }
}

/// Comprehensive health check with detailed status
pub async fn detailed_health_check(pool: &DbPool) -> Result<HealthStatus> {
    let start = std::time::Instant::now();
    
    // Test basic connectivity
    let row = sqlx::query("SELECT 1 as test")
        .fetch_one(pool)
        .await?;
    
    let test_value: i32 = row.try_get("test")?;
    
    // Get pool statistics
    let stats = pool_stats(pool).await;
    
    // Check if we can query actual tables
    let table_count = sqlx::query("SELECT COUNT(*) as count FROM sqlite_master WHERE type='table'")
        .fetch_one(pool)
        .await
        .and_then(|row| {
            let count: i64 = row.try_get("count")?;
            Ok(count)
        })
        .unwrap_or(0);
    
    let elapsed = start.elapsed();
    
    Ok(HealthStatus {
        healthy: test_value == 1,
        connection_time_ms: elapsed.as_millis() as u64,
        pool_size: stats.size,
        idle_connections: stats.idle,
        table_count,
        database_url: "sqlite".to_string(), // Don't expose full URL for security
    })
}

#[derive(Debug)]
pub struct PoolStats {
    pub size: u32,
    pub idle: u32,
}

#[derive(Debug, serde::Serialize)]
pub struct HealthStatus {
    pub healthy: bool,
    pub connection_time_ms: u64,
    pub pool_size: u32,
    pub idle_connections: u32,
    pub table_count: i64,
    pub database_url: String,
}