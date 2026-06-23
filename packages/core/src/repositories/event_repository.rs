use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::event::{Event, CreateEvent, EventStub, CreateEventStub, EventHandler, CreateEventHandler, HandlerType};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct EventRepository {
    pool: SqlitePool,
}

impl EventRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    // Event operations
    pub async fn create_event(&self, event: CreateEvent) -> Result<Event> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let payload_json = serde_json::to_string(&event.payload)?;

        sqlx::query(
            r#"
            INSERT INTO events (id, event_type, source, payload, correlation_id, processed, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&event.event_type)
        .bind(&event.source)
        .bind(&payload_json)
        .bind(&event.correlation_id)
        .bind(false)
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_event_by_id(&id).await
    }

    pub async fn find_event_by_id(&self, id: &str) -> Result<Event> {
        let row = sqlx::query("SELECT * FROM events WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_event(row).await
    }

    pub async fn find_all_events(&self) -> Result<Vec<Event>> {
        let rows = sqlx::query("SELECT * FROM events ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let mut events = Vec::new();
        for row in rows {
            events.push(self.row_to_event(row).await?);
        }
        Ok(events)
    }

    pub async fn find_unprocessed_events(&self) -> Result<Vec<Event>> {
        let rows = sqlx::query("SELECT * FROM events WHERE processed = 0 ORDER BY created_at ASC")
            .fetch_all(&self.pool)
            .await?;

        let mut events = Vec::new();
        for row in rows {
            events.push(self.row_to_event(row).await?);
        }
        Ok(events)
    }

    pub async fn mark_event_processed(&self, id: &str) -> Result<()> {
        let now = Utc::now();
        sqlx::query("UPDATE events SET processed = 1, processed_at = ? WHERE id = ?")
            .bind(&now.to_rfc3339())
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // Event Stub operations
    pub async fn create_event_stub(&self, stub: CreateEventStub) -> Result<EventStub> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let config_json = serde_json::to_string(&stub.handler_config)?;

        sqlx::query(
            r#"
            INSERT INTO event_stubs (id, name, description, event_type, handler_config, enabled, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&stub.name)
        .bind(&stub.description)
        .bind(&stub.event_type)
        .bind(&config_json)
        .bind(stub.enabled)
        .bind(&now.to_rfc3339())
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_event_stub_by_id(&id).await
    }

    pub async fn find_event_stub_by_id(&self, id: &str) -> Result<EventStub> {
        let row = sqlx::query("SELECT * FROM event_stubs WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_event_stub(row).await
    }

    pub async fn find_event_stubs_by_type(&self, event_type: &str) -> Result<Vec<EventStub>> {
        let rows = sqlx::query("SELECT * FROM event_stubs WHERE event_type = ? AND enabled = 1")
            .bind(event_type)
            .fetch_all(&self.pool)
            .await?;

        let mut stubs = Vec::new();
        for row in rows {
            stubs.push(self.row_to_event_stub(row).await?);
        }
        Ok(stubs)
    }

    // Event Handler operations
    pub async fn create_event_handler(&self, handler: CreateEventHandler) -> Result<EventHandler> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let config_json = serde_json::to_string(&handler.handler_config)?;
        let handler_type_str = serde_json::to_string(&handler.handler_type)?;

        sqlx::query(
            r#"
            INSERT INTO event_handlers (id, name, description, handler_type, handler_config, enabled, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&handler.name)
        .bind(&handler.description)
        .bind(&handler_type_str)
        .bind(&config_json)
        .bind(handler.enabled)
        .bind(&now.to_rfc3339())
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_event_handler_by_id(&id).await
    }

    pub async fn find_event_handler_by_id(&self, id: &str) -> Result<EventHandler> {
        let row = sqlx::query("SELECT * FROM event_handlers WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_event_handler(row).await
    }

    pub async fn find_all_event_handlers(&self) -> Result<Vec<EventHandler>> {
        let rows = sqlx::query("SELECT * FROM event_handlers ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let mut handlers = Vec::new();
        for row in rows {
            handlers.push(self.row_to_event_handler(row).await?);
        }
        Ok(handlers)
    }

    // Helper methods
    async fn row_to_event(&self, row: sqlx::sqlite::SqliteRow) -> Result<Event> {
        let payload_json: String = row.try_get("payload")?;
        let payload = serde_json::from_str(&payload_json)?;

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let processed_at: Option<DateTime<Utc>> = match row.try_get::<Option<String>, _>("processed_at") {
            Ok(Some(pa_str)) => Some(DateTime::parse_from_rfc3339(&pa_str)?.with_timezone(&Utc)),
            Ok(None) => None,
            Err(_) => None,
        };

        Ok(Event {
            id: row.try_get("id")?,
            event_type: row.try_get("event_type")?,
            source: row.try_get("source")?,
            payload,
            correlation_id: row.try_get::<Option<String>, _>("correlation_id")?,
            processed: row.try_get("processed")?,
            error_message: row.try_get::<Option<String>, _>("error_message")?,
            created_at,
            processed_at,
        })
    }

    async fn row_to_event_stub(&self, row: sqlx::sqlite::SqliteRow) -> Result<EventStub> {
        let config_json: String = row.try_get("handler_config")?;
        let handler_config = serde_json::from_str(&config_json)?;

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let updated_at_str: String = row.try_get("updated_at")?;
        let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?.with_timezone(&Utc);

        Ok(EventStub {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            description: row.try_get::<Option<String>, _>("description")?,
            event_type: row.try_get("event_type")?,
            handler_config,
            enabled: row.try_get("enabled")?,
            created_at,
            updated_at,
        })
    }

    async fn row_to_event_handler(&self, row: sqlx::sqlite::SqliteRow) -> Result<EventHandler> {
        let handler_type_str: String = row.try_get("handler_type")?;
        let handler_type: HandlerType = serde_json::from_str(&handler_type_str)?;

        let config_json: String = row.try_get("handler_config")?;
        let handler_config = serde_json::from_str(&config_json)?;

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let updated_at_str: String = row.try_get("updated_at")?;
        let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?.with_timezone(&Utc);

        Ok(EventHandler {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            description: row.try_get::<Option<String>, _>("description")?,
            handler_type,
            handler_config,
            enabled: row.try_get("enabled")?,
            created_at,
            updated_at,
        })
    }
}