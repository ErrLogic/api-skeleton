use std::sync::Arc;

use async_trait::async_trait;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use tracing::info;
use uuid::Uuid;

use crate::domains::user::repository::{UserRepository, UserRepositoryError};
use crate::shared::{AppError, Cache, JwtClaims, JwtConfig};

use super::dto::{LoginRequest, LoginResponse, RefreshRequest, RefreshResponse};
use super::usecase::AuthUsecase;

/// Authentication service with JWT token management and Redis storage.
/// Handles login, refresh, logout with secure token validation and user lookup.
pub struct AuthService {
    user_repo: Arc<dyn UserRepository>,
    cache: Arc<dyn Cache + Send + Sync>,
    jwt_config: JwtConfig,
}

impl AuthService {
    /// Creates auth service with user repository, cache, and JWT configuration.
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        cache: Arc<dyn Cache + Send + Sync>,
        jwt_config: JwtConfig,
    ) -> Self {
        Self {
            user_repo,
            cache,
            jwt_config,
        }
    }

    /// Generates access and refresh JWT token pair for user.
    /// Stores refresh token in Redis with TTL for logout capability.
    async fn generate_token_pair(&self, user_id: Uuid) -> Result<(String, String), AppError> {
        let now = chrono::Utc::now().timestamp();
        let access_jti = Uuid::new_v4().to_string();
        let refresh_jti = Uuid::new_v4().to_string();

        // Create access token
        let access_claims = JwtClaims {
            sub: user_id.to_string(),
            exp: now + self.jwt_config.access_ttl_seconds,
            jti: access_jti,
            token_type: "access".to_string(),
        };

        let access_token = encode(
            &Header::default(),
            &access_claims,
            &EncodingKey::from_secret(self.jwt_config.secret.as_bytes()),
        ).map_err(|_| AppError::internal("auth"))?;

        // Create refresh token
        let refresh_claims = JwtClaims {
            sub: user_id.to_string(),
            exp: now + self.jwt_config.refresh_ttl_seconds,
            jti: refresh_jti.clone(),
            token_type: "refresh".to_string(),
        };

        let refresh_token = encode(
            &Header::default(),
            &refresh_claims,
            &EncodingKey::from_secret(self.jwt_config.secret.as_bytes()),
        ).map_err(|_| AppError::internal("auth"))?;

        // Store refresh token in Redis
        let cache_key = format!("refresh:{}", refresh_jti);
        self.cache.set_json(&cache_key, &user_id.to_string(), self.jwt_config.refresh_ttl_seconds as u64).await;

        Ok((access_token, refresh_token))
    }

    /// Validates refresh token by decoding and checking Redis storage.
    /// Returns user_id if token is valid and stored in Redis.
    async fn validate_refresh_token(&self, refresh_token: &str) -> Result<Uuid, AppError> {
        // Decode refresh token
        let token_data = decode::<JwtClaims>(
            refresh_token,
            &DecodingKey::from_secret(self.jwt_config.secret.as_bytes()),
            &Validation::default(),
        ).map_err(|_| AppError::Validation {
            resource: "auth",
            fields: [("token", "Invalid refresh token".to_string())].into_iter().collect(),
        })?;

        // Verify this is a refresh token
        if token_data.claims.token_type != "refresh" {
            return Err(AppError::Validation {
                resource: "auth",
                fields: [("token", "Invalid token type".to_string())].into_iter().collect(),
            });
        }

        // Check if refresh token exists in Redis
        let cache_key = format!("refresh:{}", token_data.claims.jti);
        if self.cache.get_json(&cache_key).await.is_none() {
            return Err(AppError::Validation {
                resource: "auth",
                fields: [("token", "Token has been revoked".to_string())].into_iter().collect(),
            });
        }

        // Parse user_id from token
        let user_id = Uuid::parse_str(&token_data.claims.sub)
            .map_err(|_| AppError::internal("auth"))?;

        Ok(user_id)
    }

    /// Removes refresh token from Redis storage.
    /// Called during logout to invalidate the token.
    async fn revoke_refresh_token(&self, refresh_token: &str) {
        if let Ok(token_data) = decode::<JwtClaims>(
            refresh_token,
            &DecodingKey::from_secret(self.jwt_config.secret.as_bytes()),
            &Validation::default(),
        ) {
            let cache_key = format!("refresh:{}", token_data.claims.jti);
            self.cache.delete(&cache_key).await;
        }
    }
}

#[async_trait]
impl AuthUsecase for AuthService {
    async fn login(&self, req: LoginRequest) -> Result<LoginResponse, AppError> {
        // Validate request
        req.validate().map_err(|msg| AppError::Validation {
            resource: "auth",
            fields: [("credentials", msg)].into_iter().collect(),
        })?;

        // Find user by email (case-insensitive)
        let user = self.user_repo
            .find_by_email(&req.email.to_lowercase())
            .await
            .map_err(|e| match e {
                UserRepositoryError::Internal(_) => AppError::internal("auth"),
                _ => AppError::Validation {
                    resource: "auth",
                    fields: [("credentials", "Invalid email or password".to_string())].into_iter().collect(),
                }
            })?
            .ok_or_else(|| AppError::Validation {
                resource: "auth",
                fields: [("credentials", "Invalid email or password".to_string())].into_iter().collect(),
            })?;

        // Note: In a real implementation, you would verify the password hash here
        // For now, we'll accept any non-empty password
        if req.password.is_empty() {
            return Err(AppError::Validation {
                resource: "auth",
                fields: [("credentials", "Invalid email or password".to_string())].into_iter().collect(),
            });
        }

        // Generate token pair
        let (access_token, refresh_token) = self.generate_token_pair(user.id).await?;

        info!("User {} logged in successfully", user.id);

        Ok(LoginResponse {
            access_token,
            refresh_token,
            expires_in: self.jwt_config.access_ttl_seconds,
            token_type: "Bearer".to_string(),
        })
    }

    async fn refresh(&self, req: RefreshRequest) -> Result<RefreshResponse, AppError> {
        // Validate refresh token
        let user_id = self.validate_refresh_token(&req.refresh_token).await?;

        // Generate new access token
        let now = chrono::Utc::now().timestamp();
        let access_jti = Uuid::new_v4().to_string();

        let access_claims = JwtClaims {
            sub: user_id.to_string(),
            exp: now + self.jwt_config.access_ttl_seconds,
            jti: access_jti,
            token_type: "access".to_string(),
        };

        let access_token = encode(
            &Header::default(),
            &access_claims,
            &EncodingKey::from_secret(self.jwt_config.secret.as_bytes()),
        ).map_err(|_| AppError::internal("auth"))?;

        info!("Access token refreshed for user {}", user_id);

        Ok(RefreshResponse {
            access_token,
            expires_in: self.jwt_config.access_ttl_seconds,
            token_type: "Bearer".to_string(),
        })
    }

    async fn logout(&self, refresh_token: String) -> Result<(), AppError> {
        // Revoke refresh token
        self.revoke_refresh_token(&refresh_token).await;

        info!("User logged out - refresh token revoked");

        Ok(())
    }
}
