use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::notification::{Notification, CreateNotification, NotificationQueue, CreateNotificationQueue, NotificationType, NotificationStatus, QueueStatus};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct NotificationRepository {
    pool: SqlitePool,
}

impl NotificationRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    // Notification operations
    pub async fn create_notification(&self, notification: CreateNotification) -> Result<Notification> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let metadata_json = serde_json::to_string(&notification.metadata)?;
        let notification_type_str = serde_json::to_string(&notification.notification_type)?;
        let status_str = serde_json::to_string(&NotificationStatus::Pending)?;

        sqlx::query(
            r#"
            INSERT INTO notifications (id, user_id, notification_type, title, message, status, metadata, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&notification.user_id)
        .bind(&notification_type_str)
        .bind(&notification.title)
        .bind(&notification.message)
        .bind(&status_str)
        .bind(&metadata_json)
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_notification_by_id(&id).await
    }

    pub async fn find_notification_by_id(&self, id: &str) -> Result<Notification> {
        let row = sqlx::query("SELECT * FROM notifications WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_notification(row).await
    }

    pub async fn find_notifications_by_user(&self, user_id: &str) -> Result<Vec<Notification>> {
        let rows = sqlx::query("SELECT * FROM notifications WHERE user_id = ? ORDER BY created_at DESC")
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        let mut notifications = Vec::new();
        for row in rows {
            notifications.push(self.row_to_notification(row).await?);
        }
        Ok(notifications)
    }

    pub async fn find_pending_notifications(&self) -> Result<Vec<Notification>> {
        let status_str = serde_json::to_string(&NotificationStatus::Pending)?;
        let rows = sqlx::query("SELECT * FROM notifications WHERE status = ? ORDER BY created_at ASC")
            .bind(&status_str)
            .fetch_all(&self.pool)
            .await?;

        let mut notifications = Vec::new();
        for row in rows {
            notifications.push(self.row_to_notification(row).await?);
        }
        Ok(notifications)
    }

    pub async fn mark_notification_sent(&self, id: &str) -> Result<()> {
        let now = Utc::now();
        let status_str = serde_json::to_string(&NotificationStatus::Sent)?;
        sqlx::query("UPDATE notifications SET status = ?, sent_at = ? WHERE id = ?")
            .bind(&status_str)
            .bind(&now.to_rfc3339())
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn mark_notification_failed(&self, id: &str, _error_message: &str) -> Result<()> {
        let status_str = serde_json::to_string(&NotificationStatus::Failed)?;
        sqlx::query("UPDATE notifications SET status = ? WHERE id = ?")
            .bind(&status_str)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // Notification Queue operations
    pub async fn create_queue_item(&self, item: CreateNotificationQueue) -> Result<NotificationQueue> {
        let id = Uuid::new_v4().to_string();
        let queue_status_str = serde_json::to_string(&item.queue_status)?;

        sqlx::query(
            r#"
            INSERT INTO notification_queue (id, notification_id, queue_status, retry_count, scheduled_at)
            VALUES (?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&item.notification_id)
        .bind(&queue_status_str)
        .bind(0)
        .bind(&item.scheduled_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_queue_item_by_id(&id).await
    }

    pub async fn find_queue_item_by_id(&self, id: &str) -> Result<NotificationQueue> {
        let row = sqlx::query("SELECT * FROM notification_queue WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_queue_item(row).await
    }

    pub async fn find_queued_items(&self) -> Result<Vec<NotificationQueue>> {
        let queue_status_str = serde_json::to_string(&QueueStatus::Queued)?;
        let rows = sqlx::query(
            "SELECT * FROM notification_queue WHERE queue_status = ? AND scheduled_at <= datetime('now') ORDER BY scheduled_at ASC"
        )
        .bind(&queue_status_str)
        .fetch_all(&self.pool)
        .await?;

        let mut items = Vec::new();
        for row in rows {
            items.push(self.row_to_queue_item(row).await?);
        }
        Ok(items)
    }

    pub async fn mark_queue_item_processing(&self, id: &str) -> Result<()> {
        let queue_status_str = serde_json::to_string(&QueueStatus::Processing)?;
        sqlx::query("UPDATE notification_queue SET queue_status = ? WHERE id = ?")
            .bind(&queue_status_str)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn mark_queue_item_completed(&self, id: &str) -> Result<()> {
        let now = Utc::now();
        let queue_status_str = serde_json::to_string(&QueueStatus::Completed)?;
        sqlx::query("UPDATE notification_queue SET queue_status = ?, processed_at = ? WHERE id = ?")
            .bind(&queue_status_str)
            .bind(&now.to_rfc3339())
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn mark_queue_item_failed(&self, id: &str, error_message: &str) -> Result<()> {
        let _now = Utc::now();
        let queue_status_str = serde_json::to_string(&QueueStatus::Failed)?;
        sqlx::query("UPDATE notification_queue SET queue_status = ?, error_message = ?, retry_count = retry_count + 1 WHERE id = ?")
            .bind(&queue_status_str)
            .bind(error_message)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // Helper methods
    async fn row_to_notification(&self, row: sqlx::sqlite::SqliteRow) -> Result<Notification> {
        let notification_type_str: String = row.try_get("notification_type")?;
        let notification_type: NotificationType = serde_json::from_str(&notification_type_str)?;

        let status_str: String = row.try_get("status")?;
        let status: NotificationStatus = serde_json::from_str(&status_str)?;

        let metadata_json: String = row.try_get("metadata")?;
        let metadata = serde_json::from_str(&metadata_json).unwrap_or_default();

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let sent_at: Option<DateTime<Utc>> = match row.try_get::<Option<String>, _>("sent_at") {
            Ok(Some(sa_str)) => Some(DateTime::parse_from_rfc3339(&sa_str)?.with_timezone(&Utc)),
            Ok(None) => None,
            Err(_) => None,
        };

        Ok(Notification {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            notification_type,
            title: row.try_get("title")?,
            message: row.try_get("message")?,
            status,
            metadata,
            created_at,
            sent_at,
        })
    }

    async fn row_to_queue_item(&self, row: sqlx::sqlite::SqliteRow) -> Result<NotificationQueue> {
        let queue_status_str: String = row.try_get("queue_status")?;
        let queue_status: QueueStatus = serde_json::from_str(&queue_status_str)?;

        let scheduled_at_str: String = row.try_get("scheduled_at")?;
        let scheduled_at = DateTime::parse_from_rfc3339(&scheduled_at_str)?.with_timezone(&Utc);

        let processed_at: Option<DateTime<Utc>> = match row.try_get::<Option<String>, _>("processed_at") {
            Ok(Some(pa_str)) => Some(DateTime::parse_from_rfc3339(&pa_str)?.with_timezone(&Utc)),
            Ok(None) => None,
            Err(_) => None,
        };

        Ok(NotificationQueue {
            id: row.try_get("id")?,
            notification_id: row.try_get("notification_id")?,
            queue_status,
            retry_count: row.try_get("retry_count")?,
            error_message: row.try_get::<Option<String>, _>("error_message")?,
            scheduled_at,
            processed_at,
        })
    }
}