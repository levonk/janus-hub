use axum::{
    response::{sse, Sse},
};
use futures::stream::{Stream, StreamExt};
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SseEvent {
    pub id: Option<String>,
    pub event: Option<String>,
    pub data: String,
    pub retry: Option<u32>,
}

impl From<SseEvent> for sse::Event {
    fn from(event: SseEvent) -> Self {
        let mut sse_event = sse::Event::default().data(event.data);
        
        if let Some(id) = event.id {
            sse_event = sse_event.id(id);
        }
        
        if let Some(event_type) = event.event {
            sse_event = sse_event.event(event_type);
        }
        
        if let Some(retry) = event.retry {
            sse_event = sse_event.retry(Duration::from_millis(retry as u64));
        }
        
        sse_event
    }
}

pub struct SseHandler;

impl SseHandler {
    pub fn new() -> Self {
        Self
    }

    pub fn handle_stream<S>(
        event_stream: S,
    ) -> Sse<impl Stream<Item = Result<axum::response::sse::Event, Infallible>> + Send + 'static>
    where
        S: Stream<Item = Result<SseEvent, Infallible>> + Send + 'static,
    {
        let stream = event_stream.map(|result| {
            result.map(|event| event.into())
        });

        Sse::new(stream).keep_alive(
            axum::response::sse::KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("keepalive"),
        )
    }

    pub fn create_event(data: String) -> SseEvent {
        SseEvent {
            id: None,
            event: None,
            data,
            retry: None,
        }
    }

    pub fn create_event_with_type(event_type: String, data: String) -> SseEvent {
        SseEvent {
            id: None,
            event: Some(event_type),
            data,
            retry: None,
        }
    }

    pub fn create_error_event(error: String) -> SseEvent {
        SseEvent {
            id: None,
            event: Some("error".to_string()),
            data: error,
            retry: None,
        }
    }
}

impl Default for SseHandler {
    fn default() -> Self {
        Self::new()
    }
}