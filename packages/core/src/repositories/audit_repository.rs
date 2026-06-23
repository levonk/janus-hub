use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::audit::{AuditLog, CreateAuditLog};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct AuditRepository {
    pool: SqlitePool,
}

impl AuditRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Create a new audit log entry
    pub async fn create(&self, audit: CreateAuditLog) -> Result<AuditLog> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let changes_json = audit.changes.map(|c| serde_json::to_string(&c)).transpose()?;

        sqlx::query(
            r#"
            INSERT INTO audit_log (id, user_id, action, resource_type, resource_id, changes, ip_address, user_agent, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&audit.user_id)
        .bind(&audit.action)
        .bind(&audit.resource_type)
        .bind(&audit.resource_id)
        .bind(&changes_json)
        .bind(&audit.ip_address)
        .bind(&audit.user_agent)
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_by_id(&id).await
    }

    /// Find an audit log entry by ID
    pub async fn find_by_id(&self, id: &str) -> Result<AuditLog> {
        let row = sqlx::query("SELECT * FROM audit_log WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_audit_log(row).await
    }

    /// Find all audit log entries
    pub async fn find_all(&self) -> Result<Vec<AuditLog>> {
        let rows = sqlx::query("SELECT * FROM audit_log ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let mut audit_logs = Vec::new();
        for row in rows {
            audit_logs.push(self.row_to_audit_log(row).await?);
        }
        Ok(audit_logs)
    }

    /// Find audit log entries by user ID
    pub async fn find_by_user(&self, user_id: &str) -> Result<Vec<AuditLog>> {
        let rows = sqlx::query("SELECT * FROM audit_log WHERE user_id = ? ORDER BY created_at DESC")
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        let mut audit_logs = Vec::new();
        for row in rows {
            audit_logs.push(self.row_to_audit_log(row).await?);
        }
        Ok(audit_logs)
    }

    /// Find audit log entries by action
    pub async fn find_by_action(&self, action: &str) -> Result<Vec<AuditLog>> {
        let rows = sqlx::query("SELECT * FROM audit_log WHERE action = ? ORDER BY created_at DESC")
            .bind(action)
            .fetch_all(&self.pool)
            .await?;

        let mut audit_logs = Vec::new();
        for row in rows {
            audit_logs.push(self.row_to_audit_log(row).await?);
        }
        Ok(audit_logs)
    }

    /// Find audit log entries by resource
    pub async fn find_by_resource(&self, resource_type: &str, resource_id: &str) -> Result<Vec<AuditLog>> {
        let rows = sqlx::query(
            "SELECT * FROM audit_log WHERE resource_type = ? AND resource_id = ? ORDER BY created_at DESC"
        )
        .bind(resource_type)
        .bind(resource_id)
        .fetch_all(&self.pool)
        .await?;

        let mut audit_logs = Vec::new();
        for row in rows {
            audit_logs.push(self.row_to_audit_log(row).await?);
        }
        Ok(audit_logs)
    }

    /// Find audit log entries within a date range
    pub async fn find_by_date_range(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Vec<AuditLog>> {
        let rows = sqlx::query(
            "SELECT * FROM audit_log WHERE created_at >= ? AND created_at <= ? ORDER BY created_at DESC"
        )
        .bind(&start.to_rfc3339())
        .bind(&end.to_rfc3339())
        .fetch_all(&self.pool)
        .await?;

        let mut audit_logs = Vec::new();
        for row in rows {
            audit_logs.push(self.row_to_audit_log(row).await?);
        }
        Ok(audit_logs)
    }

    /// Helper method to convert a database row to an AuditLog
    async fn row_to_audit_log(&self, row: sqlx::sqlite::SqliteRow) -> Result<AuditLog> {
        let changes: Option<serde_json::Value> = match row.try_get::<Option<String>, _>("changes") {
            Ok(Some(c_json)) => Some(serde_json::from_str(&c_json)?),
            Ok(None) => None,
            Err(_) => None,
        };

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        Ok(AuditLog {
            id: row.try_get("id")?,
            user_id: row.try_get::<Option<String>, _>("user_id")?,
            action: row.try_get("action")?,
            resource_type: row.try_get("resource_type")?,
            resource_id: row.try_get("resource_id")?,
            changes,
            ip_address: row.try_get::<Option<String>, _>("ip_address")?,
            user_agent: row.try_get::<Option<String>, _>("user_agent")?,
            created_at,
        })
    }
}