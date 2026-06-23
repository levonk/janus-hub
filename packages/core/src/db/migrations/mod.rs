use sqlx::SqlitePool;
use anyhow::Result;
use tracing::{info, error};

/// Run database migrations
pub async fn run_migrations(pool: &SqlitePool) -> Result<()> {
    info!("Running database migrations...");
    
    // For now, we'll use a simpler approach - read the SQL file and execute it
    // In production, you'd want to use sqlx-cli or a proper migration system
    let schema_sql = include_str!("000_initial_schema.sql");
    
    sqlx::query(schema_sql)
        .execute(pool)
        .await
        .map_err(|e| {
            error!("Migration failed: {}", e);
            anyhow::anyhow!("Migration execution failed: {}", e)
        })?;
    
    info!("Database migrations completed successfully");
    Ok(())
}

/// Rollback database migrations (basic implementation)
pub async fn rollback_migrations(pool: &SqlitePool) -> Result<()> {
    info!("Rolling back database migrations...");
    
    // For SQLite, we'd typically drop all tables
    // This is a simplified rollback - in production you'd want proper versioned migrations
    let tables = vec![
        "audit_log", "harness_state", "harness_runs", "harnesses",
        "notification_queue", "notifications", "api_tokens", "sessions", "users",
        "event_handlers", "event_stubs", "events", "knowledge", "skills", "mcp_tools", "tasks"
    ];
    
    for table in tables {
        let query = format!("DROP TABLE IF EXISTS {}", table);
        sqlx::query(&query)
            .execute(pool)
            .await
            .map_err(|e| {
                error!("Failed to drop table {}: {}", table, e);
                anyhow::anyhow!("Rollback failed for table {}: {}", table, e)
            })?;
    }
    
    info!("Database rollback completed");
    Ok(())
}