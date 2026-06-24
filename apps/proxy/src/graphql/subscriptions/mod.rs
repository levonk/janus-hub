use async_graphql::{Subscription, SimpleObject, ID};
use futures_util::stream::Stream;

#[derive(SimpleObject)]
pub struct TaskUpdate {
    pub id: ID,
    pub status: String,
}

pub struct TaskSubscription;

impl Default for TaskSubscription {
    fn default() -> Self {
        Self
    }
}

#[Subscription]
impl TaskSubscription {
    async fn task_updates(&self) -> impl Stream<Item = TaskUpdate> {
        futures_util::stream::iter(vec![
            TaskUpdate {
                id: ID::from("1"),
                status: "in_progress".to_string(),
            },
        ])
    }
}
