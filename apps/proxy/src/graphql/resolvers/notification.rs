use async_graphql::{Object, SimpleObject, ID};

#[derive(SimpleObject)]
pub struct Notification {
    pub id: ID,
    pub title: String,
    pub message: String,
    pub read: bool,
    pub created_at: String,
}

pub struct NotificationQuery;

impl Default for NotificationQuery {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl NotificationQuery {
    async fn notifications(&self) -> Vec<Notification> {
        vec![]
    }

    async fn notification(&self, _id: ID) -> Option<Notification> {
        None
    }
}

pub struct NotificationMutation;

impl Default for NotificationMutation {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl NotificationMutation {
    async fn mark_read(&self, _id: ID) -> Option<Notification> {
        None
    }

    async fn mark_all_read(&self) -> Vec<Notification> {
        vec![]
    }
}
