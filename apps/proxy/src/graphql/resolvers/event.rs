use async_graphql::{Object, SimpleObject, ID};

#[derive(SimpleObject)]
pub struct Event {
    pub id: ID,
    pub event_type: String,
    pub payload: String,
    pub created_at: String,
}

pub struct EventQuery;

impl Default for EventQuery {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl EventQuery {
    async fn events(&self) -> Vec<Event> {
        vec![]
    }

    async fn event(&self, _id: ID) -> Option<Event> {
        None
    }
}

pub struct EventMutation;

impl Default for EventMutation {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl EventMutation {
    async fn create_event(&self, _event_type: String, _payload: String) -> Event {
        Event {
            id: ID::from("1"),
            event_type: _event_type,
            payload: _payload,
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }
}
