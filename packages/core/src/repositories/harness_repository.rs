use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::harness::{Harness, CreateHarness, HarnessRun, CreateHarnessRun, HarnessState, CreateHarnessState, HarnessStatus};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct HarnessRepository {
    pool: SqlitePool,
}

impl HarnessRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    // Harness operations
    pub async fn create_harness(&self, harness: CreateHarness) -> Result<Harness> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let metadata_json = serde_json::to_string(&harness.metadata)?;
        let config_json = serde_json::to_string(&harness.harness_config)?;

        sqlx::query(
            r#"
            INSERT INTO harnesses (id, name, description, harness_config, enabled, metadata, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&harness.name)
        .bind(&harness.description)
        .bind(&config_json)
        .bind(harness.enabled)
        .bind(&metadata_json)
        .bind(&now.to_rfc3339())
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_harness_by_id(&id).await
    }

    pub async fn find_harness_by_id(&self, id: &str) -> Result<Harness> {
        let row = sqlx::query("SELECT * FROM harnesses WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_harness(row).await
    }

    pub async fn find_harness_by_name(&self, name: &str) -> Result<Harness> {
        let row = sqlx::query("SELECT * FROM harnesses WHERE name = ?")
            .bind(name)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_harness(row).await
    }

    pub async fn find_all_harnesses(&self) -> Result<Vec<Harness>> {
        let rows = sqlx::query("SELECT * FROM harnesses ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let mut harnesses = Vec::new();
        for row in rows {
            harnesses.push(self.row_to_harness(row).await?);
        }
        Ok(harnesses)
    }

    // Harness Run operations
    pub async fn create_harness_run(&self, run: CreateHarnessRun) -> Result<HarnessRun> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let status_str = serde_json::to_string(&run.status)?;
        let input_data_json = run.input_data.map(|d| serde_json::to_string(&d)).transpose()?;
        let output_data_json = run.output_data.map(|d| serde_json::to_string(&d)).transpose()?;

        sqlx::query(
            r#"
            INSERT INTO harness_runs (id, harness_id, status, input_data, output_data, error_message, started_at, completed_at, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&run.harness_id)
        .bind(&status_str)
        .bind(&input_data_json)
        .bind(&output_data_json)
        .bind(&run.error_message)
        .bind(&run.started_at.map(|d| d.to_rfc3339()))
        .bind(&run.completed_at.map(|d| d.to_rfc3339()))
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_harness_run_by_id(&id).await
    }

    pub async fn find_harness_run_by_id(&self, id: &str) -> Result<HarnessRun> {
        let row = sqlx::query("SELECT * FROM harness_runs WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_harness_run(row).await
    }

    pub async fn find_harness_runs_by_harness(&self, harness_id: &str) -> Result<Vec<HarnessRun>> {
        let rows = sqlx::query("SELECT * FROM harness_runs WHERE harness_id = ? ORDER BY created_at DESC")
            .bind(harness_id)
            .fetch_all(&self.pool)
            .await?;

        let mut runs = Vec::new();
        for row in rows {
            runs.push(self.row_to_harness_run(row).await?);
        }
        Ok(runs)
    }

    pub async fn update_harness_run_status(&self, id: &str, status: HarnessStatus, error_message: Option<String>) -> Result<()> {
        let now = Utc::now();
        let status_str = serde_json::to_string(&status)?;
        let now_str = now.to_rfc3339();
        
        let query = if status == HarnessStatus::Running {
            sqlx::query("UPDATE harness_runs SET status = ?, started_at = ? WHERE id = ?")
                .bind(&status_str)
                .bind(&now_str)
                .bind(id)
        } else if status == HarnessStatus::Completed || status == HarnessStatus::Failed {
            sqlx::query("UPDATE harness_runs SET status = ?, completed_at = ?, error_message = ? WHERE id = ?")
                .bind(&status_str)
                .bind(&now_str)
                .bind(&error_message)
                .bind(id)
        } else {
            sqlx::query("UPDATE harness_runs SET status = ? WHERE id = ?")
                .bind(&status_str)
                .bind(id)
        };

        query.execute(&self.pool).await?;
        Ok(())
    }

    // Harness State operations
    pub async fn create_harness_state(&self, state: CreateHarnessState) -> Result<HarnessState> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let state_value_json = serde_json::to_string(&state.state_value)?;

        sqlx::query(
            r#"
            INSERT INTO harness_state (id, harness_run_id, state_key, state_value, updated_at)
            VALUES (?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&state.harness_run_id)
        .bind(&state.state_key)
        .bind(&state_value_json)
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_harness_state_by_id(&id).await
    }

    pub async fn find_harness_state_by_id(&self, id: &str) -> Result<HarnessState> {
        let row = sqlx::query("SELECT * FROM harness_state WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_harness_state(row).await
    }

    pub async fn find_harness_state_by_run(&self, harness_run_id: &str) -> Result<Vec<HarnessState>> {
        let rows = sqlx::query("SELECT * FROM harness_state WHERE harness_run_id = ? ORDER BY state_key")
            .bind(harness_run_id)
            .fetch_all(&self.pool)
            .await?;

        let mut states = Vec::new();
        for row in rows {
            states.push(self.row_to_harness_state(row).await?);
        }
        Ok(states)
    }

    pub async fn upsert_harness_state(&self, harness_run_id: &str, state_key: &str, state_value: serde_json::Value) -> Result<()> {
        let now = Utc::now();
        let state_value_json = serde_json::to_string(&state_value)?;

        // Try to update first
        let result = sqlx::query(
            "UPDATE harness_state SET state_value = ?, updated_at = ? WHERE harness_run_id = ? AND state_key = ?"
        )
        .bind(&state_value_json)
        .bind(&now.to_rfc3339())
        .bind(harness_run_id)
        .bind(state_key)
        .execute(&self.pool)
        .await?;

        // If no rows were updated, insert a new state
        if result.rows_affected() == 0 {
            let id = Uuid::new_v4().to_string();
            sqlx::query(
                "INSERT INTO harness_state (id, harness_run_id, state_key, state_value, updated_at) VALUES (?, ?, ?, ?, ?)"
            )
            .bind(&id)
            .bind(harness_run_id)
            .bind(state_key)
            .bind(&state_value_json)
            .bind(&now.to_rfc3339())
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    // Helper methods
    async fn row_to_harness(&self, row: sqlx::sqlite::SqliteRow) -> Result<Harness> {
        let config_json: String = row.try_get("harness_config")?;
        let harness_config = serde_json::from_str(&config_json)?;

        let metadata_json: String = row.try_get("metadata")?;
        let metadata = serde_json::from_str(&metadata_json).unwrap_or_default();

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let updated_at_str: String = row.try_get("updated_at")?;
        let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?.with_timezone(&Utc);

        Ok(Harness {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            description: row.try_get::<Option<String>, _>("description")?,
            harness_config,
            enabled: row.try_get("enabled")?,
            metadata,
            created_at,
            updated_at,
        })
    }

    async fn row_to_harness_run(&self, row: sqlx::sqlite::SqliteRow) -> Result<HarnessRun> {
        let status_str: String = row.try_get("status")?;
        let status: HarnessStatus = serde_json::from_str(&status_str)?;

        let input_data: Option<serde_json::Value> = match row.try_get::<Option<String>, _>("input_data") {
            Ok(Some(id_json)) => Some(serde_json::from_str(&id_json)?),
            Ok(None) => None,
            Err(_) => None,
        };

        let output_data: Option<serde_json::Value> = match row.try_get::<Option<String>, _>("output_data") {
            Ok(Some(od_json)) => Some(serde_json::from_str(&od_json)?),
            Ok(None) => None,
            Err(_) => None,
        };

        let started_at: Option<DateTime<Utc>> = match row.try_get::<Option<String>, _>("started_at") {
            Ok(Some(sa_str)) => Some(DateTime::parse_from_rfc3339(&sa_str)?.with_timezone(&Utc)),
            Ok(None) => None,
            Err(_) => None,
        };

        let completed_at: Option<DateTime<Utc>> = match row.try_get::<Option<String>, _>("completed_at") {
            Ok(Some(ca_str)) => Some(DateTime::parse_from_rfc3339(&ca_str)?.with_timezone(&Utc)),
            Ok(None) => None,
            Err(_) => None,
        };

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        Ok(HarnessRun {
            id: row.try_get("id")?,
            harness_id: row.try_get("harness_id")?,
            status,
            input_data,
            output_data,
            error_message: row.try_get::<Option<String>, _>("error_message")?,
            started_at,
            completed_at,
            created_at,
        })
    }

    async fn row_to_harness_state(&self, row: sqlx::sqlite::SqliteRow) -> Result<HarnessState> {
        let state_value_json: String = row.try_get("state_value")?;
        let state_value = serde_json::from_str(&state_value_json)?;

        let updated_at_str: String = row.try_get("updated_at")?;
        let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?.with_timezone(&Utc);

        Ok(HarnessState {
            id: row.try_get("id")?,
            harness_run_id: row.try_get("harness_run_id")?,
            state_key: row.try_get("state_key")?,
            state_value,
            updated_at,
        })
    }
}