use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::resource::{McpTool, CreateMcpTool, Skill, CreateSkill, Knowledge, CreateKnowledge, SkillType};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct ResourceRepository {
    pool: SqlitePool,
}

impl ResourceRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    // MCP Tool operations
    pub async fn create_mcp_tool(&self, tool: CreateMcpTool) -> Result<McpTool> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let metadata_json = serde_json::to_string(&tool.metadata)?;
        let schema_json = serde_json::to_string(&tool.tool_schema)?;

        sqlx::query(
            r#"
            INSERT INTO mcp_tools (id, name, description, server_url, server_name, tool_schema, 
                                 version, enabled, metadata, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&tool.name)
        .bind(&tool.description)
        .bind(&tool.server_url)
        .bind(&tool.server_name)
        .bind(&schema_json)
        .bind(&tool.version)
        .bind(tool.enabled)
        .bind(&metadata_json)
        .bind(&now.to_rfc3339())
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_mcp_tool_by_id(&id).await
    }

    pub async fn find_mcp_tool_by_id(&self, id: &str) -> Result<McpTool> {
        let row = sqlx::query("SELECT * FROM mcp_tools WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_mcp_tool(row).await
    }

    pub async fn find_all_mcp_tools(&self) -> Result<Vec<McpTool>> {
        let rows = sqlx::query("SELECT * FROM mcp_tools ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let mut tools = Vec::new();
        for row in rows {
            tools.push(self.row_to_mcp_tool(row).await?);
        }
        Ok(tools)
    }

    // Skill operations
    pub async fn create_skill(&self, skill: CreateSkill) -> Result<Skill> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let metadata_json = serde_json::to_string(&skill.metadata)?;
        let skill_type_str = serde_json::to_string(&skill.skill_type)?;

        sqlx::query(
            r#"
            INSERT INTO skills (id, name, description, version, skill_path, skill_type, 
                              enabled, metadata, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&skill.name)
        .bind(&skill.description)
        .bind(&skill.version)
        .bind(&skill.skill_path)
        .bind(&skill_type_str)
        .bind(skill.enabled)
        .bind(&metadata_json)
        .bind(&now.to_rfc3339())
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_skill_by_id(&id).await
    }

    pub async fn find_skill_by_id(&self, id: &str) -> Result<Skill> {
        let row = sqlx::query("SELECT * FROM skills WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_skill(row).await
    }

    pub async fn find_all_skills(&self) -> Result<Vec<Skill>> {
        let rows = sqlx::query("SELECT * FROM skills ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let mut skills = Vec::new();
        for row in rows {
            skills.push(self.row_to_skill(row).await?);
        }
        Ok(skills)
    }

    // Knowledge operations
    pub async fn create_knowledge(&self, knowledge: CreateKnowledge) -> Result<Knowledge> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        let tags_json = serde_json::to_string(&knowledge.tags)?;
        let metadata_json = serde_json::to_string(&knowledge.metadata)?;

        sqlx::query(
            r#"
            INSERT INTO knowledge (id, title, content, knowledge_type, source, tags, metadata, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&knowledge.title)
        .bind(&knowledge.content)
        .bind(&knowledge.knowledge_type)
        .bind(&knowledge.source)
        .bind(&tags_json)
        .bind(&metadata_json)
        .bind(&now.to_rfc3339())
        .bind(&now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        self.find_knowledge_by_id(&id).await
    }

    pub async fn find_knowledge_by_id(&self, id: &str) -> Result<Knowledge> {
        let row = sqlx::query("SELECT * FROM knowledge WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        self.row_to_knowledge(row).await
    }

    pub async fn find_all_knowledge(&self) -> Result<Vec<Knowledge>> {
        let rows = sqlx::query("SELECT * FROM knowledge ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let mut knowledge = Vec::new();
        for row in rows {
            knowledge.push(self.row_to_knowledge(row).await?);
        }
        Ok(knowledge)
    }

    // Helper methods
    async fn row_to_mcp_tool(&self, row: sqlx::sqlite::SqliteRow) -> Result<McpTool> {
        let schema_json: String = row.try_get("tool_schema")?;
        let tool_schema = serde_json::from_str(&schema_json)?;

        let metadata_json: String = row.try_get("metadata")?;
        let metadata = serde_json::from_str(&metadata_json).unwrap_or_default();

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let updated_at_str: String = row.try_get("updated_at")?;
        let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?.with_timezone(&Utc);

        Ok(McpTool {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            description: row.try_get::<Option<String>, _>("description")?,
            server_url: row.try_get::<Option<String>, _>("server_url")?,
            server_name: row.try_get::<Option<String>, _>("server_name")?,
            tool_schema,
            version: row.try_get::<Option<String>, _>("version")?,
            enabled: row.try_get("enabled")?,
            metadata,
            created_at,
            updated_at,
        })
    }

    async fn row_to_skill(&self, row: sqlx::sqlite::SqliteRow) -> Result<Skill> {
        let skill_type_str: String = row.try_get("skill_type")?;
        let skill_type: SkillType = serde_json::from_str(&skill_type_str)?;

        let metadata_json: String = row.try_get("metadata")?;
        let metadata = serde_json::from_str(&metadata_json).unwrap_or_default();

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let updated_at_str: String = row.try_get("updated_at")?;
        let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?.with_timezone(&Utc);

        Ok(Skill {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            description: row.try_get::<Option<String>, _>("description")?,
            version: row.try_get("version")?,
            skill_path: row.try_get("skill_path")?,
            skill_type,
            enabled: row.try_get("enabled")?,
            metadata,
            created_at,
            updated_at,
        })
    }

    async fn row_to_knowledge(&self, row: sqlx::sqlite::SqliteRow) -> Result<Knowledge> {
        let tags_json: String = row.try_get("tags")?;
        let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();

        let metadata_json: String = row.try_get("metadata")?;
        let metadata = serde_json::from_str(&metadata_json).unwrap_or_default();

        let created_at_str: String = row.try_get("created_at")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at_str)?.with_timezone(&Utc);

        let updated_at_str: String = row.try_get("updated_at")?;
        let updated_at = DateTime::parse_from_rfc3339(&updated_at_str)?.with_timezone(&Utc);

        Ok(Knowledge {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            content: row.try_get("content")?,
            knowledge_type: row.try_get::<Option<String>, _>("knowledge_type")?,
            source: row.try_get::<Option<String>, _>("source")?,
            tags,
            metadata,
            created_at,
            updated_at,
        })
    }
}