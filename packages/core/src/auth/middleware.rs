use super::{AuthConfig, AuthContext, AuthCredentials, AuthError, AuthUser, AuthPluginRegistry};
use axum::{
    extract::{Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use std::collections::HashMap;
use std::sync::Arc;

/// Authentication state for Axum
#[derive(Clone)]
pub struct AuthState {
    pub registry: Arc<AuthPluginRegistry>,
}

/// Authentication middleware for Axum
pub async fn auth_middleware(
    State(state): State<AuthState>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let headers = request.headers().clone();
    let credentials = extract_credentials(&headers);

    let context = AuthContext {
        request_id: uuid::Uuid::new_v4().to_string(),
        client_ip: extract_client_ip(&headers),
        user_agent: extract_user_agent(&headers),
        timestamp: chrono::Utc::now(),
    };

    let auth = match state.registry.get_active_plugin().await {
        Ok(a) => a,
        Err(_) => {
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    match auth.authenticate(credentials, &context).await {
        Ok(result) => {
            // Add user information to request extensions
            request.extensions_mut().insert(result.user);
            Ok(next.run(request).await)
        }
        Err(AuthError::AuthenticationFailed(msg)) => {
            tracing::warn!("Authentication failed: {}", msg);
            Err(StatusCode::UNAUTHORIZED)
        }
        Err(AuthError::InvalidCredentials(msg)) => {
            tracing::warn!("Invalid credentials: {}", msg);
            Err(StatusCode::UNAUTHORIZED)
        }
        Err(AuthError::TokenError(msg)) => {
            tracing::warn!("Token error: {}", msg);
            Err(StatusCode::UNAUTHORIZED)
        }
        Err(e) => {
            tracing::error!("Authentication error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Optional authentication middleware - allows unauthenticated access
pub async fn optional_auth_middleware(
    State(state): State<AuthState>,
    mut request: Request,
    next: Next,
) -> Response {
    let headers = request.headers().clone();
    let credentials = extract_credentials(&headers);

    let context = AuthContext {
        request_id: uuid::Uuid::new_v4().to_string(),
        client_ip: extract_client_ip(&headers),
        user_agent: extract_user_agent(&headers),
        timestamp: chrono::Utc::now(),
    };

    let auth = match state.registry.get_active_plugin().await {
        Ok(a) => a,
        Err(_) => {
            return next.run(request).await;
        }
    };

    match auth.authenticate(credentials, &context).await {
        Ok(result) => {
            request.extensions_mut().insert(result.user);
        }
        Err(_) => {
            // Allow request to proceed without authentication
        }
    }

    next.run(request).await
}

/// Extract authentication credentials from headers
fn extract_credentials(headers: &HeaderMap) -> AuthCredentials {
    // Check for Bearer token (JWT or session)
    if let Some(auth_header) = headers.get(header::AUTHORIZATION) {
        if let Ok(auth_str) = auth_header.to_str() {
            if auth_str.starts_with("Bearer ") {
                let token = auth_str[7..].to_string();
                return AuthCredentials::Bearer { token };
            } else if auth_str.starts_with("Basic ") {
                // Basic authentication
                if let Ok(decoded) = base64::decode(&auth_str[6..]) {
                    if let Ok(auth_str) = String::from_utf8(decoded) {
                        if let Some((username, password)) = auth_str.split_once(':') {
                            return AuthCredentials::Basic {
                                username: username.to_string(),
                                password: password.to_string(),
                            };
                        }
                    }
                }
            }
        }
    }

    // Check for API key
    if let Some(api_key) = headers.get("X-API-Key") {
        if let Ok(key) = api_key.to_str() {
            return AuthCredentials::ApiKey {
                key: key.to_string(),
            };
        }
    }

    // Check for custom headers (X-header authentication)
    let mut header_map = HashMap::new();
    for (name, value) in headers.iter() {
        if let Ok(value_str) = value.to_str() {
            if name.as_str().starts_with("X-") {
                header_map.insert(name.as_str().to_string(), value_str.to_string());
            }
        }
    }

    if !header_map.is_empty() {
        return AuthCredentials::Header { headers: header_map };
    }

    // Default to no credentials
    AuthCredentials::None
}

/// Extract client IP from headers
fn extract_client_ip(headers: &HeaderMap) -> Option<String> {
    headers
        .get("X-Forwarded-For")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or(s).to_string())
        .or_else(|| {
            headers
                .get("X-Real-IP")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string())
        })
}

/// Extract user agent from headers
fn extract_user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

/// Extract user from request extensions
pub fn extract_user(request: &Request) -> Option<AuthUser> {
    request.extensions().get::<AuthUser>().cloned()
}

/// Require authentication - returns 401 if no user
pub fn require_auth(request: &Request) -> Result<AuthUser, StatusCode> {
    extract_user(request).ok_or(StatusCode::UNAUTHORIZED)
}

/// Check if user has required role
pub fn require_role(request: &Request, role: &str) -> Result<AuthUser, StatusCode> {
    let user = require_auth(request)?;
    if user.roles.contains(&role.to_string()) {
        Ok(user)
    } else {
        Err(StatusCode::FORBIDDEN)
    }
}

/// Check if user has required permission
pub fn require_permission(request: &Request, permission: &str) -> Result<AuthUser, StatusCode> {
    let user = require_auth(request)?;
    if user.permissions.contains(&permission.to_string()) {
        Ok(user)
    } else {
        Err(StatusCode::FORBIDDEN)
    }
}
