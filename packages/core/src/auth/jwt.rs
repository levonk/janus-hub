use super::{AuthConfig, AuthContext, AuthCredentials, AuthError, AuthResult, AuthUser, Authentication};
use async_trait::async_trait;
use chrono::{Duration, TimeZone, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// JWT claims
#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String, // Subject (user_id)
    exp: usize,  // Expiration time
    iat: usize,  // Issued at
    iss: String, // Issuer
    aud: String, // Audience
    username: String,
    roles: Vec<String>,
    permissions: Vec<String>,
}

/// JWT authentication
pub struct JwtAuth {
    config: AuthConfig,
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    algorithm: Algorithm,
}

impl JwtAuth {
    pub fn new(config: AuthConfig) -> Result<Self, AuthError> {
        let jwt_config = config.jwt.as_ref().ok_or_else(|| {
            AuthError::ConfigurationError("JWT configuration not provided".to_string())
        })?;

        let algorithm = match jwt_config.algorithm {
            super::JwtAlgorithm::HS256 => Algorithm::HS256,
            super::JwtAlgorithm::RS256 => Algorithm::RS256,
        };

        let encoding_key = match algorithm {
            Algorithm::HS256 => EncodingKey::from_secret(jwt_config.secret.as_ref()),
            Algorithm::RS256 => {
                // For RS256, the secret should be a PEM-encoded private key
                EncodingKey::from_rsa_pem(jwt_config.secret.as_ref()).map_err(|e| {
                    AuthError::ConfigurationError(format!("Invalid RSA private key: {}", e))
                })?
            }
            _ => {
                return Err(AuthError::ConfigurationError(format!(
                    "Unsupported algorithm: {:?}",
                    algorithm
                )))
            }
        };

        let decoding_key = match algorithm {
            Algorithm::HS256 => DecodingKey::from_secret(jwt_config.secret.as_ref()),
            Algorithm::RS256 => {
                // For RS256, the secret should be a PEM-encoded public key
                DecodingKey::from_rsa_pem(jwt_config.secret.as_ref()).map_err(|e| {
                    AuthError::ConfigurationError(format!("Invalid RSA public key: {}", e))
                })?
            }
            _ => {
                return Err(AuthError::ConfigurationError(format!(
                    "Unsupported algorithm: {:?}",
                    algorithm
                )))
            }
        };

        Ok(Self {
            config,
            encoding_key,
            decoding_key,
            algorithm,
        })
    }

    fn create_token(&self, user: &AuthUser, expiration_hours: i64) -> Result<String, AuthError> {
        let jwt_config = self.config.jwt.as_ref().ok_or_else(|| {
            AuthError::ConfigurationError("JWT configuration not provided".to_string())
        })?;

        let now = Utc::now();
        let exp = now + Duration::hours(expiration_hours);

        let claims = Claims {
            sub: user.user_id.clone(),
            exp: exp.timestamp() as usize,
            iat: now.timestamp() as usize,
            iss: jwt_config.issuer.clone(),
            aud: jwt_config.audience.clone(),
            username: user.username.clone(),
            roles: user.roles.clone(),
            permissions: user.permissions.clone(),
        };

        encode(&Header::default(), &claims, &self.encoding_key).map_err(|e| {
            AuthError::TokenError(format!("Failed to create token: {}", e))
        })
    }

    fn verify_token(&self, token: &str) -> Result<Claims, AuthError> {
        let jwt_config = self.config.jwt.as_ref().ok_or_else(|| {
            AuthError::ConfigurationError("JWT configuration not provided".to_string())
        })?;

        let mut validation = Validation::new(self.algorithm);
        validation.set_issuer(&[&jwt_config.issuer]);
        validation.set_audience(&[&jwt_config.audience]);

        let token_data = decode::<Claims>(token, &self.decoding_key, &validation).map_err(|e| {
            AuthError::TokenError(format!("Failed to verify token: {}", e))
        })?;

        Ok(token_data.claims)
    }
}

#[async_trait]
impl Authentication for JwtAuth {
    fn name(&self) -> &str {
        "jwt"
    }

    async fn authenticate(
        &self,
        credentials: AuthCredentials,
        _context: &AuthContext,
    ) -> Result<AuthResult, AuthError> {
        // JWT authentication typically validates a token, not credentials
        // For initial authentication, you'd use another method (e.g., YAML) to get a user, then issue a token
        match credentials {
            AuthCredentials::Bearer { token } => {
                let claims = self.verify_token(&token)?;
                let user = AuthUser {
                    user_id: claims.sub,
                    username: claims.username,
                    email: None,
                    roles: claims.roles,
                    permissions: claims.permissions,
                    metadata: HashMap::new(),
                };
                Ok(AuthResult {
                    user,
                    token: Some(token),
                    expires_at: Some(Utc.timestamp_opt(claims.exp as i64, 0).unwrap()),
                })
            }
            _ => Err(AuthError::InvalidCredentials(
                "JWT authentication requires Bearer token".to_string(),
            )),
        }
    }

    async fn validate_token(&self, token: &str, _context: &AuthContext) -> Result<AuthUser, AuthError> {
        let claims = self.verify_token(token)?;
        Ok(AuthUser {
            user_id: claims.sub,
            username: claims.username,
            email: None,
            roles: claims.roles,
            permissions: claims.permissions,
            metadata: HashMap::new(),
        })
    }

    async fn refresh_token(&self, token: &str, _context: &AuthContext) -> Result<AuthResult, AuthError> {
        let claims = self.verify_token(token)?;
        let jwt_config = self.config.jwt.as_ref().ok_or_else(|| {
            AuthError::ConfigurationError("JWT configuration not provided".to_string())
        })?;

        let user = AuthUser {
            user_id: claims.sub,
            username: claims.username,
            email: None,
            roles: claims.roles,
            permissions: claims.permissions,
            metadata: HashMap::new(),
        };

        let new_token = self.create_token(&user, jwt_config.refresh_expiration_hours)?;
        let expires_at = Utc::now() + Duration::hours(jwt_config.refresh_expiration_hours);

        Ok(AuthResult {
            user,
            token: Some(new_token),
            expires_at: Some(expires_at),
        })
    }

    async fn revoke_token(&self, _token: &str, _context: &AuthContext) -> Result<(), AuthError> {
        // JWT tokens are stateless, so revocation requires a blacklist or token store
        // For now, we'll return success but in production you'd add the token to a blacklist
        Ok(())
    }

    fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    fn config(&self) -> &AuthConfig {
        &self.config
    }

    fn clone_box(&self) -> Box<dyn Authentication> {
        Box::new(JwtAuth::new(self.config.clone()).unwrap())
    }
}
