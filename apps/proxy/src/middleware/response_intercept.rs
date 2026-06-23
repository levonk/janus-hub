use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
};
use tracing::{debug, info, instrument};
use uuid::Uuid;

#[instrument(skip_all)]
pub async fn response_interceptor(
    req: Request,
    next: Next,
) -> Response {
    // Try to get request context from extensions
    let request_id = req
        .extensions()
        .get::<super::request_intercept::RequestContext>()
        .map(|ctx| ctx.request_id.clone())
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let start_time = req
        .extensions()
        .get::<super::request_intercept::RequestContext>()
        .map(|ctx| ctx.start_time);

    let response = next.run(req).await;
    let status = response.status();
    let duration = start_time.map(|start| start.elapsed());

    info!(
        request_id = %request_id,
        status = %status,
        duration_ms = duration.map(|d| d.as_millis()),
        "Response sent"
    );

    debug!(
        request_id = %request_id,
        status = %status,
        "Response details"
    );

    response
}
