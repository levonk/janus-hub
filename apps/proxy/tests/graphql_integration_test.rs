use async_graphql::Request;
use janus_proxy::{build_schema, JanusSchema};

#[tokio::test]
async fn test_graphql_schema_builds() {
    let _schema: JanusSchema = build_schema();
    assert!(true); // If this compiles, the schema builds successfully
}

#[tokio::test]
async fn test_graphql_tasks_query() {
    let schema: JanusSchema = build_schema();
    let request = Request::new("{ tasks { id title status } }");
    let response = schema.execute(request).await;
    assert!(response.errors.is_empty());
}

#[tokio::test]
async fn test_graphql_task_query() {
    let schema: JanusSchema = build_schema();
    let request = Request::new("{ task(id: \"1\") { id title } }");
    let response = schema.execute(request).await;
    assert!(response.errors.is_empty());
}

#[tokio::test]
async fn test_graphql_create_task_mutation() {
    let schema: JanusSchema = build_schema();
    let request = Request::new(
        "mutation { createTask(title: \"Test Task\", description: \"Test Description\") { id title } }"
    );
    let response = schema.execute(request).await;
    assert!(response.errors.is_empty());
}
