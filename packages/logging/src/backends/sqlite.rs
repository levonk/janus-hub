use crate::error::LogResult;
use crate::logger::{Logger, LogLevel, LogEntry};
use async_trait::async_trait;
use sqlx::sqlite::SqlitePool;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct SqliteBackend {
    log_level: Arc<Mutex<LogLevel>>,
    pool: SqlitePool,
}

impl SqliteBackend {
    pub async fn new(database_url: &str, log_level: LogLevel) -> LogResult<Self> {
        let pool = SqlitePool::connect(database_url).await?;

        // Create logs table if it doesn't exist
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                level TEXT NOT NULL,
                message TEXT NOT NULL,
                context TEXT,
                module TEXT,
                request_id TEXT,
                user_id TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&pool)
        .await?;

        Ok(Self {
            log_level: Arc::new(Mutex::new(log_level)),
            pool,
        })
    }

    async fn insert_log(&self, entry: &LogEntry) -> LogResult<()> {
        let context_json = serde_json::to_string(&entry.context)?;
        
        sqlx::query(
            r#"
            INSERT INTO logs (timestamp, level, message, context, module, request_id, user_id)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(entry.timestamp.to_rfc3339())
        .bind(entry.level.to_string())
        .bind(&entry.message)
        .bind(context_json)
        .bind(&entry.module)
        .bind(&entry.request_id)
        .bind(&entry.user_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

#[async_trait]
impl Logger for SqliteBackend {
    async fn log(&self, entry: LogEntry) -> LogResult<()> {
        let current_level = *self.log_level.lock().await;
        if entry.level >= current_level {
            self.insert_log(&entry).await?;
        }
        Ok(())
    }

    fn set_level(&mut self, level: LogLevel) {
        if let Ok(mut guard) = self.log_level.try_lock() {
            *guard = level;
        }
    }

    fn get_level(&self) -> LogLevel {
        if let Ok(guard) = self.log_level.try_lock() {
            *guard
        } else {
            LogLevel::Info
        }
    }
}
