#[cfg(feature = "middleware")]
use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use std::sync::Arc;
use crate::authz::{Authorization, AuthorizationError, Permission};

/// Authorization middleware state
#[cfg(feature = "middleware")]
#[derive(Clone)]
pub struct AuthorizationState {
    authorizer: Arc<dyn Authorization>,
}

#[cfg(feature = "middleware")]
impl AuthorizationState {
    /// Create a new authorization state
    pub fn new(authorizer: Arc<dyn Authorization>) -> Self {
        Self { authorizer }
    }
    
    /// Get the authorizer
    pub fn authorizer(&self) -> &Arc<dyn Authorization> {
        &self.authorizer
    }
}

/// Authorization middleware for Axum
#[cfg(feature = "middleware")]
pub async fn authorization_middleware(
    State(state): State<AuthorizationState>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Extract user ID from request (this would typically come from authentication middleware)
    let user_id = request
        .headers()
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("anonymous");
    
    // Extract resource and action from the request
    let resource = extract_resource(&request);
    let action = extract_action(&request);
    
    // Create permission check
    let permission = Permission::allow(resource.to_string(), action.to_string());
    
    // Check authorization
    match state.authorizer.authorize(user_id, &permission) {
        Ok(true) => Ok(next.run(request).await),
        Ok(false) => Err(StatusCode::FORBIDDEN),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Extract resource from request
#[cfg(feature = "middleware")]
fn extract_resource(request: &Request) -> &str {
    // Simple extraction based on URI path
    // In production, this would be more sophisticated
    let path = request.uri().path();
    
    // Extract the first segment of the path
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    
    if segments.is_empty() {
        return "root";
    }
    
    // Map common paths to resources
    match segments[0] {
        "graphql" => "graphql",
        "api" => {
            if segments.len() > 1 {
                segments[1]
            } else {
                "api"
            }
        }
        "tasks" => "tasks",
        "resources" => "resources",
        "events" => "events",
        "users" => "users",
        "notifications" => "notifications",
        "harness" => "harness",
        _ => segments[0],
    }
}

/// Extract action from request
#[cfg(feature = "middleware")]
fn extract_action(request: &Request) -> &str {
    // Map HTTP methods to actions
    match request.method().as_str() {
        "GET" => "read",
        "POST" => "create",
        "PUT" => "update",
        "PATCH" => "update",
        "DELETE" => "delete",
        _ => "unknown",
    }
}

/// Authorization error response
#[cfg(feature = "middleware")]
#[derive(Debug)]
pub struct AuthorizationMiddlewareError;

#[cfg(feature = "middleware")]
impl Into<StatusCode> for AuthorizationMiddlewareError {
    fn into(self) -> StatusCode {
        StatusCode::INTERNAL_SERVER_ERROR
    }
}

#[cfg(test)]
#[cfg(feature = "middleware")]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Method, HeaderMap, HeaderValue},
    };
    
    #[test]
    fn test_extract_resource() {
        let request = Request::builder()
            .uri("/api/tasks")
            .body(Body::empty())
            .unwrap();
        
        let resource = extract_resource(&request);
        assert_eq!(resource, "tasks");
    }
    
    #[test]
    fn test_extract_resource_graphql() {
        let request = Request::builder()
            .uri("/graphql")
            .body(Body::empty())
            .unwrap();
        
        let resource = extract_resource(&request);
        assert_eq!(resource, "graphql");
    }
    
    #[test]
    fn test_extract_action_get() {
        let request = Request::builder()
            .method(Method::GET)
            .uri("/api/tasks")
            .body(Body::empty())
            .unwrap();
        
        let action = extract_action(&request);
        assert_eq!(action, "read");
    }
    
    #[test]
    fn test_extract_action_post() {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/tasks")
            .body(Body::empty())
            .unwrap();
        
        let action = extract_action(&request);
        assert_eq!(action, "create");
    }
    
    #[test]
    fn test_extract_action_delete() {
        let request = Request::builder()
            .method(Method::DELETE)
            .uri("/api/tasks/123")
            .body(Body::empty())
            .unwrap();
        
        let action = extract_action(&request);
        assert_eq!(action, "delete");
    }
}
