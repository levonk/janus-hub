use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::user::{User, CreateUser, Session, CreateSession, ApiToken, CreateApiToken, UserRole};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct UserRepository {
    pool: SqlitePool,
}

impl UserRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    // User operations
    pub async fn create_user(&self, user: CreateUser) -> Result<User> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let metadata_json = serde_json::to_string(&user.metadata)?;
        let role_str = serde_json::to_string(&user.role)?;

        sqlx::query(
            r#"
            INSERT INTO users (id, username, email, password_hash, role, enabled, metadata, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&user.username)
        .bind(&user.email)
        .bind(&user.password_hash)
        .bind(&role_str)
        .bind(user.enabled)
        .bind(&metadata_json)
        .bind(&now.to_rfc3339())
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_user_by_id(&id).await
    }

    pub async fn find_user_by_id(&self, id: &str) -> Result<User> {
        let row = sqlx::query("SELECT * FROM users WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_user(row).await
    }

    pub async fn find_user_by_username(&self, username: &str) -> Result<User> {
        let row = sqlx::query("SELECT * FROM users WHERE username = ?")
            .bind(username)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_user(row).await
    }

    pub async fn find_user_by_email(&self, email: &str) -> Result<User> {
        let row = sqlx::query("SELECT * FROM users WHERE email = ?")
            .bind(email)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_user(row).await
    }

    pub async fn find_all_users(&self) -> Result<Vec<User>> {
        let rows = sqlx::query("SELECT * FROM users ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let mut users = Vec::new();
        for row in rows {
            users.push(self.row_to_user(row).await?);
        }
        Ok(users)
    }

    // Session operations
    pub async fn create_session(&self, session: CreateSession) -> Result<Session> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        sqlx::query(
            r#"
            INSERT INTO sessions (id, user_id, token, expires_at, created_at)
            VALUES (?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&session.user_id)
        .bind(&session.token)
        .bind(&session.expires_at.to_rfc3339())
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_session_by_id(&id).await
    }

    pub async fn find_session_by_id(&self, id: &str) -> Result<Session> {
        let row = sqlx::query("SELECT * FROM sessions WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_session(row).await
    }

    pub async fn find_session_by_token(&self, token: &str) -> Result<Session> {
        let row = sqlx::query("SELECT * FROM sessions WHERE token = ?")
            .bind(token)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_session(row).await
    }

    pub async fn delete_session(&self, id: &str) -> Result<()> {
        sqlx::query("DELETE FROM sessions WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // API Token operations
    pub async fn create_api_token(&self, token: CreateApiToken) -> Result<ApiToken> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let scopes_json = serde_json::to_string(&token.scopes)?;

        sqlx::query(
            r#"
            INSERT INTO api_tokens (id, user_id, token_hash, name, scopes, expires_at, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&token.user_id)
        .bind(&token.token_hash)
        .bind(&token.name)
        .bind(&scopes_json)
        .bind(&token.expires_at.map(|d| d.to_rfc3339()))
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_api_token_by_id(&id).await
    }

    pub async fn find_api_token_by_id(&self, id: &str) -> Result<ApiToken> {
        let row = sqlx::query("SELECT * FROM api_tokens WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_api_token(row).await
    }

    pub async fn find_api_token_by_hash(&self, token_hash: &str) -> Result<ApiToken> {
        let row = sqlx::query("SELECT * FROM api_tokens WHERE token_hash = ?")
            .bind(token_hash)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_api_token(row).await
    }

    // Helper methods
    async fn row_to_user(&self, row: sqlx::sqlite::SqliteRow) -> Result<User> {
        let role_str: String = row.try_get("role")?;
        let role: UserRole = serde_json::from_str(&role_str)?;

        let metadata_json: String = row.try_get("metadata")?;
        let metadata = serde_json::from_str(&metadata_json).unwrap_or_default();

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let updated_at_str: String = row.try_get("updated_at")?;
        let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?.with_timezone(&Utc);

        Ok(User {
            id: row.try_get("id")?,
            username: row.try_get("username")?,
            email: row.try_get("email")?,
            password_hash: row.try_get("password_hash")?,
            role,
            enabled: row.try_get("enabled")?,
            metadata,
            created_at,
            updated_at,
        })
    }

    async fn row_to_session(&self, row: sqlx::sqlite::SqliteRow) -> Result<Session> {
        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let expires_at_str: String = row.try_get("expires_at")?;
        let expires_at = DateTime::parse_from_rfc3339(&expires_at_str)?.with_timezone(&Utc);

        Ok(Session {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            token: row.try_get("token")?,
            expires_at,
            created_at,
        })
    }

    async fn row_to_api_token(&self, row: sqlx::sqlite::SqliteRow) -> Result<ApiToken> {
        let scopes_json: String = row.try_get("scopes")?;
        let scopes: Vec<String> = serde_json::from_str(&scopes_json).unwrap_or_default();

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let expires_at: Option<DateTime<Utc>> = match row.try_get::<Option<String>, _>("expires_at") {
            Ok(Some(ea_str)) => Some(DateTime::parse_from_rfc3339(&ea_str)?.with_timezone(&Utc)),
            Ok(None) => None,
            Err(_) => None,
        };

        let last_used_at: Option<DateTime<Utc>> = match row.try_get::<Option<String>, _>("last_used_at") {
            Ok(Some(lu_str)) => Some(DateTime::parse_from_rfc3339(&lu_str)?.with_timezone(&Utc)),
            Ok(None) => None,
            Err(_) => None,
        };

        Ok(ApiToken {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            token_hash: row.try_get("token_hash")?,
            name: row.try_get::<Option<String>, _>("name")?,
            scopes,
            expires_at,
            created_at,
            last_used_at,
        })
    }
}