use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::task::{Task, CreateTask, UpdateTask, TaskStatus, TaskPriority};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct TaskRepository {
    pool: SqlitePool,
}

impl TaskRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Create a new task
    pub async fn create(&self, task: CreateTask) -> Result<Task> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let tags_json = serde_json::to_string(&task.tags)?;
        let metadata_json = serde_json::to_string(&task.metadata)?;
        let status_str = serde_json::to_string(&task.status)?;
        let priority_str = serde_json::to_string(&task.priority)?;
        let due_date_str = task.due_date.map(|d| d.to_rfc3339());

        sqlx::query(
            r#"
            INSERT INTO tasks (id, title, description, status, parent_id, tags, metadata, 
                              assignee, priority, due_date, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&task.title)
        .bind(&task.description)
        .bind(&status_str)
        .bind(&task.parent_id)
        .bind(&tags_json)
        .bind(&metadata_json)
        .bind(&task.assignee)
        .bind(&priority_str)
        .bind(&due_date_str)
        .bind(&now.to_rfc3339())
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_by_id(&id).await
    }

    /// Find a task by ID
    pub async fn find_by_id(&self, id: &str) -> Result<Task> {
        let row = sqlx::query("SELECT * FROM tasks WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_task(row).await
    }

    /// Find all tasks
    pub async fn find_all(&self) -> Result<Vec<Task>> {
        let rows = sqlx::query("SELECT * FROM tasks ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let mut tasks = Vec::new();
        for row in rows {
            tasks.push(self.row_to_task(row).await?);
        }
        Ok(tasks)
    }

    /// Find tasks by status
    pub async fn find_by_status(&self, status: TaskStatus) -> Result<Vec<Task>> {
        let status_str = serde_json::to_string(&status)?;
        let rows = sqlx::query("SELECT * FROM tasks WHERE status = ? ORDER BY created_at DESC")
            .bind(&status_str)
            .fetch_all(&self.pool)
            .await?;

        let mut tasks = Vec::new();
        for row in rows {
            tasks.push(self.row_to_task(row).await?);
        }
        Ok(tasks)
    }

    /// Find tasks by parent ID
    pub async fn find_by_parent(&self, parent_id: &str) -> Result<Vec<Task>> {
        let rows = sqlx::query("SELECT * FROM tasks WHERE parent_id = ? ORDER BY created_at DESC")
            .bind(parent_id)
            .fetch_all(&self.pool)
            .await?;

        let mut tasks = Vec::new();
        for row in rows {
            tasks.push(self.row_to_task(row).await?);
        }
        Ok(tasks)
    }

    /// Find tasks by assignee
    pub async fn find_by_assignee(&self, assignee: &str) -> Result<Vec<Task>> {
        let rows = sqlx::query("SELECT * FROM tasks WHERE assignee = ? ORDER BY created_at DESC")
            .bind(assignee)
            .fetch_all(&self.pool)
            .await?;

        let mut tasks = Vec::new();
        for row in rows {
            tasks.push(self.row_to_task(row).await?);
        }
        Ok(tasks)
    }

    /// Update a task
    pub async fn update(&self, id: &str, task: UpdateTask) -> Result<Task> {
        let now = Utc::now();
        let mut query = String::from("UPDATE tasks SET updated_at = ?");
        let mut params: Vec<String> = vec![now.to_rfc3339()];

        if let Some(title) = &task.title {
            query.push_str(&format!(", title = ?"));
            params.push(title.clone());
        }
        if let Some(description) = &task.description {
            query.push_str(&format!(", description = ?"));
            params.push(description.clone());
        }
        if let Some(status) = &task.status {
            query.push_str(&format!(", status = ?"));
            params.push(serde_json::to_string(status)?);
        }
        if let Some(parent_id) = &task.parent_id {
            query.push_str(&format!(", parent_id = ?"));
            params.push(parent_id.clone());
        }
        if let Some(tags) = &task.tags {
            query.push_str(&format!(", tags = ?"));
            params.push(serde_json::to_string(tags)?);
        }
        if let Some(metadata) = &task.metadata {
            query.push_str(&format!(", metadata = ?"));
            params.push(serde_json::to_string(metadata)?);
        }
        if let Some(assignee) = &task.assignee {
            query.push_str(&format!(", assignee = ?"));
            params.push(assignee.clone());
        }
        if let Some(priority) = &task.priority {
            query.push_str(&format!(", priority = ?"));
            params.push(serde_json::to_string(priority)?);
        }
        if let Some(due_date) = &task.due_date {
            query.push_str(&format!(", due_date = ?"));
            params.push(due_date.to_rfc3339());
        }
        if let Some(completed_at) = &task.completed_at {
            query.push_str(&format!(", completed_at = ?"));
            params.push(completed_at.to_rfc3339());
        }

        query.push_str(&format!(" WHERE id = ?"));
        params.push(id.to_string());

        let mut query_builder = sqlx::query(&query);
        for param in params {
            query_builder = query_builder.bind(param);
        }

        query_builder.execute(&self.pool).await?;

        self.find_by_id(id).await
    }

    /// Delete a task
    pub async fn delete(&self, id: &str) -> Result<()> {
        sqlx::query("DELETE FROM tasks WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Helper method to convert a database row to a Task
    async fn row_to_task(&self, row: sqlx::sqlite::SqliteRow) -> Result<Task> {
        let status_str: String = row.try_get("status")?;
        let status: TaskStatus = serde_json::from_str(&status_str)?;

        let priority_str: String = row.try_get("priority")?;
        let priority: TaskPriority = serde_json::from_str(&priority_str)?;

        let tags_json: String = row.try_get("tags")?;
        let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();

        let metadata_json: String = row.try_get("metadata")?;
        let metadata: serde_json::Value = serde_json::from_str(&metadata_json).unwrap_or_default();

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let updated_at_str: String = row.try_get("updated_at")?;
        let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?.with_timezone(&Utc);

        let completed_at: Option<DateTime<Utc>> = match row.try_get::<Option<String>, _>("completed_at") {
            Ok(Some(ca_str)) => Some(DateTime::parse_from_rfc3339(&ca_str)?.with_timezone(&Utc)),
            Ok(None) => None,
            Err(_) => None,
        };

        let due_date: Option<DateTime<Utc>> = match row.try_get::<Option<String>, _>("due_date") {
            Ok(Some(dd_str)) => Some(DateTime::parse_from_rfc3339(&dd_str)?.with_timezone(&Utc)),
            Ok(None) => None,
            Err(_) => None,
        };

        Ok(Task {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            description: row.try_get("description").ok(),
            status,
            parent_id: row.try_get("parent_id").ok(),
            tags,
            metadata,
            assignee: row.try_get("assignee").ok(),
            priority,
            due_date,
            created_at,
            updated_at,
            completed_at,
        })
    }
}