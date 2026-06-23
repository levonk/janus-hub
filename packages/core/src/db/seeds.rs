use sqlx::SqlitePool;
use anyhow::Result;
use tracing::info;
use crate::models::task::{CreateTask, TaskStatus, TaskPriority};
use crate::models::user::{CreateUser, UserRole};
use crate::models::resource::{CreateMcpTool, CreateSkill, CreateKnowledge, SkillType};
use crate::repositories::{TaskRepository, UserRepository, ResourceRepository};
use chrono::Utc;
use serde_json::json;

/// Seed the database with sample data for development
pub async fn seed_database(pool: &SqlitePool) -> Result<()> {
    info!("Starting database seeding...");
    
    let task_repo = TaskRepository::new(pool.clone());
    let user_repo = UserRepository::new(pool.clone());
    let resource_repo = ResourceRepository::new(pool.clone());
    
    // Seed users
    info!("Seeding users...");
    let _admin_user = user_repo.create_user(CreateUser {
        username: "admin".to_string(),
        email: "admin@janus-hub.local".to_string(),
        password_hash: "$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewY5GyYkL6x8xM5y".to_string(), // "password"
        role: UserRole::Admin,
        enabled: true,
        metadata: json!({"created_by": "seed_script"}),
    }).await?;
    
    let _test_user = user_repo.create_user(CreateUser {
        username: "testuser".to_string(),
        email: "test@janus-hub.local".to_string(),
        password_hash: "$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewY5GyYkL6x8xM5y".to_string(), // "password"
        role: UserRole::User,
        enabled: true,
        metadata: json!({"created_by": "seed_script"}),
    }).await?;
    
    info!("Created {} users", 2);
    
    // Seed tasks
    info!("Seeding tasks...");
    let parent_task = task_repo.create(CreateTask {
        title: "Set up Janus-Hub development environment".to_string(),
        description: Some("Initial setup for local development".to_string()),
        status: TaskStatus::Completed,
        parent_id: None,
        tags: vec!["setup".to_string(), "dev".to_string()],
        metadata: json!({"priority": "high"}),
        assignee: Some("admin".to_string()),
        priority: TaskPriority::High,
        due_date: Some(Utc::now() + chrono::Duration::days(7)),
    }).await?;
    
    let _subtask1 = task_repo.create(CreateTask {
        title: "Install Rust toolchain".to_string(),
        description: Some("Install stable Rust with rustup".to_string()),
        status: TaskStatus::Completed,
        parent_id: Some(parent_task.id.clone()),
        tags: vec!["rust".to_string(), "setup".to_string()],
        metadata: json!({}),
        assignee: Some("admin".to_string()),
        priority: TaskPriority::Medium,
        due_date: Some(Utc::now() + chrono::Duration::days(1)),
    }).await?;
    
    let _subtask2 = task_repo.create(CreateTask {
        title: "Configure devbox environment".to_string(),
        description: Some("Set up devbox for consistent development environment".to_string()),
        status: TaskStatus::InProgress,
        parent_id: Some(parent_task.id.clone()),
        tags: vec!["devbox".to_string(), "setup".to_string()],
        metadata: json!({}),
        assignee: Some("testuser".to_string()),
        priority: TaskPriority::Medium,
        due_date: Some(Utc::now() + chrono::Duration::days(2)),
    }).await?;
    
    info!("Created {} tasks", 3);
    
    // Seed MCP tools
    info!("Seeding MCP tools...");
    let _mcp_tool = resource_repo.create_mcp_tool(CreateMcpTool {
        name: "file-system".to_string(),
        description: Some("File system operations MCP tool".to_string()),
        server_url: Some("http://localhost:3000".to_string()),
        server_name: Some("file-server".to_string()),
        tool_schema: json!({
            "type": "object",
            "properties": {
                "operation": {"type": "string"},
                "path": {"type": "string"}
            }
        }),
        version: Some("1.0.0".to_string()),
        enabled: true,
        metadata: json!({"category": "filesystem"}),
    }).await?;
    
    info!("Created {} MCP tools", 1);
    
    // Seed skills
    info!("Seeding skills...");
    let _skill = resource_repo.create_skill(CreateSkill {
        name: "code-review".to_string(),
        description: Some("Automated code review skill".to_string()),
        version: "1.0.0".to_string(),
        skill_path: "/skills/code-review".to_string(),
        skill_type: SkillType::Builtin,
        enabled: true,
        metadata: json!({"language": "rust"}),
    }).await?;
    
    info!("Created {} skills", 1);
    
    // Seed knowledge
    info!("Seeding knowledge...");
    let _knowledge = resource_repo.create_knowledge(CreateKnowledge {
        title: "Janus-Hub Architecture Overview".to_string(),
        content: "Janus-Hub is a multi-directional AI operations platform...".to_string(),
        knowledge_type: Some("documentation".to_string()),
        source: Some("internal".to_string()),
        tags: vec!["architecture".to_string(), "docs".to_string()],
        metadata: json!({"version": "1.0"}),
    }).await?;
    
    info!("Created {} knowledge entries", 1);
    
    info!("Database seeding completed successfully");
    Ok(())
}

/// Clear all seeded data (useful for testing)
pub async fn clear_seeded_data(pool: &SqlitePool) -> Result<()> {
    info!("Clearing seeded data...");
    
    // Clear in reverse order of dependencies
    sqlx::query("DELETE FROM knowledge").execute(pool).await?;
    sqlx::query("DELETE FROM skills").execute(pool).await?;
    sqlx::query("DELETE FROM mcp_tools").execute(pool).await?;
    sqlx::query("DELETE FROM tasks").execute(pool).await?;
    sqlx::query("DELETE FROM sessions").execute(pool).await?;
    sqlx::query("DELETE FROM api_tokens").execute(pool).await?;
    sqlx::query("DELETE FROM users").execute(pool).await?;
    
    info!("Seeded data cleared successfully");
    Ok(())
}