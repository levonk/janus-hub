use async_graphql::{Object, SimpleObject, ID};

#[derive(SimpleObject)]
pub struct User {
    pub id: ID,
    pub username: String,
    pub email: String,
    pub created_at: String,
}

pub struct UserQuery;

impl Default for UserQuery {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl UserQuery {
    async fn users(&self) -> Vec<User> {
        vec![]
    }

    async fn user(&self, _id: ID) -> Option<User> {
        None
    }

    async fn me(&self) -> Option<User> {
        None
    }
}

pub struct UserMutation;

impl Default for UserMutation {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl UserMutation {
    async fn create_user(&self, _username: String, _email: String) -> User {
        User {
            id: ID::from("1"),
            username: _username,
            email: _email,
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    async fn update_user(&self, _id: ID, _username: Option<String>, _email: Option<String>) -> Option<User> {
        None
    }
}
