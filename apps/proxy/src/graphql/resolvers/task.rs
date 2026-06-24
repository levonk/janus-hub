use async_graphql::{Object, SimpleObject, ID};

#[derive(SimpleObject)]
pub struct Task {
    pub id: ID,
    pub title: String,
    pub description: String,
    pub status: String,
    pub created_at: String,
}

pub struct TaskQuery;

impl Default for TaskQuery {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl TaskQuery {
    async fn tasks(&self) -> Vec<Task> {
        vec![]
    }

    async fn task(&self, _id: ID) -> Option<Task> {
        None
    }
}

pub struct TaskMutation;

impl Default for TaskMutation {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl TaskMutation {
    async fn create_task(&self, _title: String, _description: String) -> Task {
        Task {
            id: ID::from("1"),
            title: _title,
            description: _description,
            status: "todo".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    async fn update_task(&self, _id: ID, _title: Option<String>, _description: Option<String>) -> Option<Task> {
        None
    }

    async fn delete_task(&self, _id: ID) -> bool {
        false
    }
}
