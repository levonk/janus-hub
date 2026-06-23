use axum::body::Body;
use axum::http::HeaderMap;
use bytes::Bytes;
use futures::StreamExt;
use tracing::{debug, instrument};

pub type TransformFn = fn(Bytes, &HeaderMap) -> Result<Bytes, String>;

#[derive(Clone)]
pub struct BodyTransformer {
    request_transform: Option<TransformFn>,
    response_transform: Option<TransformFn>,
}

impl BodyTransformer {
    pub fn new() -> Self {
        Self {
            request_transform: None,
            response_transform: None,
        }
    }

    pub fn with_request_transform(mut self, transform: TransformFn) -> Self {
        self.request_transform = Some(transform);
        self
    }

    pub fn with_response_transform(mut self, transform: TransformFn) -> Self {
        self.response_transform = Some(transform);
        self
    }

    #[instrument(skip(self, body))]
    pub async fn transform_request(&self, body: Bytes, headers: &HeaderMap) -> Result<Bytes, String> {
        if let Some(transform) = self.request_transform {
            debug!("Applying request transformation");
            transform(body, headers)
        } else {
            debug!("No request transformation configured");
            Ok(body)
        }
    }

    #[instrument(skip(self, body))]
    pub async fn transform_response(&self, body: Bytes, headers: &HeaderMap) -> Result<Bytes, String> {
        if let Some(transform) = self.response_transform {
            debug!("Applying response transformation");
            transform(body, headers)
        } else {
            debug!("No response transformation configured");
            Ok(body)
        }
    }
}

impl Default for BodyTransformer {
    fn default() -> Self {
        Self::new()
    }
}

pub async fn read_body_to_bytes(body: Body) -> Result<Bytes, String> {
    let mut body = body.into_data_stream();
    let mut bytes = Vec::new();
    
    while let Some(chunk) = body.next().await {
        match chunk {
            Ok(data) => bytes.extend_from_slice(&data),
            Err(e) => return Err(format!("Failed to read body: {}", e)),
        }
    }
    
    Ok(Bytes::from(bytes))
}

pub fn bytes_to_body(bytes: Bytes) -> Body {
    Body::from(bytes)
}
