#[cfg(test)]
mod tests {
    use sqlx::SqlitePool;
    use crate::db::connection::create_pool;
    use crate::db::migrations::run_migrations;
    use crate::repositories::{TaskRepository, UserRepository, ResourceRepository};
    use crate::models::task::{CreateTask, TaskStatus, TaskPriority};
    use crate::models::user::{CreateUser, UserRole};
    use crate::models::resource::{CreateMcpTool, CreateSkill, CreateKnowledge, SkillType};
    use serde_json::json;

    async fn setup_test_pool() -> SqlitePool {
        let pool = create_pool("sqlite::memory:").await.unwrap();
        run_migrations(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn test_task_repository_crud() {
        let pool = setup_test_pool().await;
        let repo = TaskRepository::new(pool);

        // Create a task
        let task = repo.create(CreateTask {
            title: "Test Task".to_string(),
            description: Some("Test description".to_string()),
            status: TaskStatus::Pending,
            parent_id: None,
            tags: vec!["test".to_string()],
            metadata: json!({}),
            assignee: None,
            priority: TaskPriority::Medium,
            due_date: None,
        }).await.unwrap();

        assert_eq!(task.title, "Test Task");
        assert_eq!(task.status, TaskStatus::Pending);

        // Find by ID
        let found = repo.find_by_id(&task.id).await.unwrap();
        assert_eq!(found.id, task.id);

        // Find all
        let all = repo.find_all().await.unwrap();
        assert_eq!(all.len(), 1);

        // Update
        let updated = repo.update(&task.id, crate::models::task::UpdateTask {
            title: Some("Updated Task".to_string()),
            status: Some(TaskStatus::InProgress),
            ..Default::default()
        }).await.unwrap();
        assert_eq!(updated.title, "Updated Task");
        assert_eq!(updated.status, TaskStatus::InProgress);

        // Delete
        repo.delete(&task.id).await.unwrap();
        let all = repo.find_all().await.unwrap();
        assert_eq!(all.len(), 0);
    }

    #[tokio::test]
    async fn test_task_repository_find_by_status() {
        let pool = setup_test_pool().await;
        let repo = TaskRepository::new(pool);

        // Create tasks with different statuses
        repo.create(CreateTask {
            title: "Pending Task".to_string(),
            description: None,
            status: TaskStatus::Pending,
            parent_id: None,
            tags: vec![],
            metadata: json!({}),
            assignee: None,
            priority: TaskPriority::Medium,
            due_date: None,
        }).await.unwrap();

        repo.create(CreateTask {
            title: "In Progress Task".to_string(),
            description: None,
            status: TaskStatus::InProgress,
            parent_id: None,
            tags: vec![],
            metadata: json!({}),
            assignee: None,
            priority: TaskPriority::Medium,
            due_date: None,
        }).await.unwrap();

        let pending = repo.find_by_status(TaskStatus::Pending).await.unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].title, "Pending Task");

        let in_progress = repo.find_by_status(TaskStatus::InProgress).await.unwrap();
        assert_eq!(in_progress.len(), 1);
        assert_eq!(in_progress[0].title, "In Progress Task");
    }

    #[tokio::test]
    async fn test_task_repository_parent_child() {
        let pool = setup_test_pool().await;
        let repo = TaskRepository::new(pool);

        // Create parent task
        let parent = repo.create(CreateTask {
            title: "Parent Task".to_string(),
            description: None,
            status: TaskStatus::Pending,
            parent_id: None,
            tags: vec![],
            metadata: json!({}),
            assignee: None,
            priority: TaskPriority::Medium,
            due_date: None,
        }).await.unwrap();

        // Create child task
        let child = repo.create(CreateTask {
            title: "Child Task".to_string(),
            description: None,
            status: TaskStatus::Pending,
            parent_id: Some(parent.id.clone()),
            tags: vec![],
            metadata: json!({}),
            assignee: None,
            priority: TaskPriority::Medium,
            due_date: None,
        }).await.unwrap();

        // Find children
        let children = repo.find_by_parent(&parent.id).await.unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].id, child.id);
    }

    #[tokio::test]
    async fn test_user_repository_crud() {
        let pool = setup_test_pool().await;
        let repo = UserRepository::new(pool);

        // Create a user
        let user = repo.create_user(CreateUser {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password_hash: "hash".to_string(),
            role: UserRole::User,
            enabled: true,
            metadata: json!({}),
        }).await.unwrap();

        assert_eq!(user.username, "testuser");
        assert_eq!(user.role, UserRole::User);

        // Find by ID
        let found = repo.find_user_by_id(&user.id).await.unwrap();
        assert_eq!(found.id, user.id);

        // Find by username
        let by_username = repo.find_user_by_username("testuser").await.unwrap();
        assert_eq!(by_username.id, user.id);

        // Find by email
        let by_email = repo.find_user_by_email("test@example.com").await.unwrap();
        assert_eq!(by_email.id, user.id);

        // Find all
        let all = repo.find_all_users().await.unwrap();
        assert_eq!(all.len(), 1);
    }

    #[tokio::test]
    async fn test_user_repository_sessions() {
        let pool = setup_test_pool().await;
        let repo = UserRepository::new(pool);

        // Create a user first
        let user = repo.create_user(CreateUser {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password_hash: "hash".to_string(),
            role: UserRole::User,
            enabled: true,
            metadata: json!({}),
        }).await.unwrap();

        // Create a session
        let session = repo.create_session(crate::models::user::CreateSession {
            user_id: user.id.clone(),
            token: "test-token".to_string(),
            expires_at: chrono::Utc::now() + chrono::Duration::hours(1),
        }).await.unwrap();

        assert_eq!(session.user_id, user.id);
        assert_eq!(session.token, "test-token");

        // Find by token
        let found = repo.find_session_by_token("test-token").await.unwrap();
        assert_eq!(found.id, session.id);

        // Delete session
        repo.delete_session(&session.id).await.unwrap();
    }

    #[tokio::test]
    async fn test_resource_repository_mcp_tools() {
        let pool = setup_test_pool().await;
        let repo = ResourceRepository::new(pool);

        // Create an MCP tool
        let tool = repo.create_mcp_tool(CreateMcpTool {
            name: "test-tool".to_string(),
            description: Some("Test MCP tool".to_string()),
            server_url: Some("http://localhost:3000".to_string()),
            server_name: Some("test-server".to_string()),
            tool_schema: json!({"type": "object"}),
            version: Some("1.0.0".to_string()),
            enabled: true,
            metadata: json!({}),
        }).await.unwrap();

        assert_eq!(tool.name, "test-tool");
        assert_eq!(tool.enabled, true);

        // Find by ID
        let found = repo.find_mcp_tool_by_id(&tool.id).await.unwrap();
        assert_eq!(found.id, tool.id);

        // Find all
        let all = repo.find_all_mcp_tools().await.unwrap();
        assert_eq!(all.len(), 1);
    }

    #[tokio::test]
    async fn test_resource_repository_skills() {
        let pool = setup_test_pool().await;
        let repo = ResourceRepository::new(pool);

        // Create a skill
        let skill = repo.create_skill(CreateSkill {
            name: "test-skill".to_string(),
            description: Some("Test skill".to_string()),
            version: "1.0.0".to_string(),
            skill_path: "/skills/test".to_string(),
            skill_type: SkillType::Builtin,
            enabled: true,
            metadata: json!({}),
        }).await.unwrap();

        assert_eq!(skill.name, "test-skill");
        assert_eq!(skill.skill_type, SkillType::Builtin);

        // Find by ID
        let found = repo.find_skill_by_id(&skill.id).await.unwrap();
        assert_eq!(found.id, skill.id);

        // Find all
        let all = repo.find_all_skills().await.unwrap();
        assert_eq!(all.len(), 1);
    }

    #[tokio::test]
    async fn test_resource_repository_knowledge() {
        let pool = setup_test_pool().await;
        let repo = ResourceRepository::new(pool);

        // Create knowledge
        let knowledge = repo.create_knowledge(CreateKnowledge {
            title: "Test Knowledge".to_string(),
            content: "Test content".to_string(),
            knowledge_type: Some("documentation".to_string()),
            source: Some("test".to_string()),
            tags: vec!["test".to_string()],
            metadata: json!({}),
        }).await.unwrap();

        assert_eq!(knowledge.title, "Test Knowledge");
        assert_eq!(knowledge.knowledge_type, Some("documentation".to_string()));

        // Find by ID
        let found = repo.find_knowledge_by_id(&knowledge.id).await.unwrap();
        assert_eq!(found.id, knowledge.id);

        // Find all
        let all = repo.find_all_knowledge().await.unwrap();
        assert_eq!(all.len(), 1);
    }

    #[tokio::test]
    async fn test_database_health_check() {
        let pool = setup_test_pool().await;
        
        let healthy = crate::db::connection::health_check(&pool).await.unwrap();
        assert!(healthy);

        let detailed = crate::db::connection::detailed_health_check(&pool).await.unwrap();
        assert!(detailed.healthy);
        assert!(detailed.table_count > 0);
    }
}