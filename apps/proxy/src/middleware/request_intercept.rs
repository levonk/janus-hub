use axum::{
    extract::Request,
    http::{HeaderMap, Method, Uri},
    middleware::Next,
    response::Response,
};
use std::time::Instant;
use tracing::{debug, info, instrument};
use uuid::Uuid;

#[derive(Clone)]
pub struct RequestContext {
    pub request_id: String,
    pub method: Method,
    pub uri: Uri,
    pub headers: HeaderMap,
    pub start_time: Instant,
}

#[instrument(skip_all)]
pub async fn request_interceptor(
    req: Request,
    next: Next,
) -> Response {
    let request_id = Uuid::new_v4().to_string();
    let method = req.method().clone();
    let uri = req.uri().clone();
    let headers = req.headers().clone();
    let start_time = Instant::now();

    let context = RequestContext {
        request_id: request_id.clone(),
        method,
        uri,
        headers,
        start_time,
    };

    info!(
        request_id = %request_id,
        method = %context.method,
        uri = %context.uri,
        "Incoming request"
    );

    debug!(
        request_id = %request_id,
        headers = ?context.headers,
        "Request headers"
    );

    // Add request ID to request extensions for downstream handlers
    let mut req = req;
    req.extensions_mut().insert(context);

    next.run(req).await
}
