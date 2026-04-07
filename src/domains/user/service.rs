use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;
use redis::AsyncCommands;
use tracing::{info, warn};

use crate::shared::{AppError, FromDomainError, FromRepositoryError, PaginatedResult, PaginationParams};

use super::dto::{CreateUserRequest, UpdateUserRequest};
use super::entity::User;
use super::error::UserDomainError;
use super::repository::{UserRepository, UserRepositoryError};
use super::usecase::UserUsecase;

/// User business logic implementation with PostgreSQL and Redis caching.
/// Validates requests, enforces email uniqueness, and caches users for 1 hour.
/// Cache keys: "user:{id}".
pub struct UserService {
    repo: Arc<dyn UserRepository>,
    redis_client: Arc<redis::Client>,
}

impl UserService {
    /// Creates service with user repository and Redis client dependencies.
    pub fn new(repo: Arc<dyn UserRepository>, redis_client: Arc<redis::Client>) -> Self {
        Self { repo, redis_client }
    }

    /// Stores user as JSON in Redis with 1-hour TTL. Logs errors but doesn't fail on cache issues.
    async fn cache_user(&self, user: &User) {
        if let Ok(mut conn) = self.redis_client.get_multiplexed_async_connection().await {
            let cache_key = format!("user:{}", user.id);
            let user_json = match serde_json::to_string(user) {
                Ok(json) => json,
                Err(e) => {
                    warn!("Failed to serialize user for cache: {}", e);
                    return;
                }
            };

            let result: Result<(), redis::RedisError> = conn.set_ex(cache_key, user_json, 3600).await;
            if let Err(e) = result {
                warn!("Failed to cache user {}: {}", user.id, e);
            } else {
                info!("Cached user {} for 1 hour", user.id);
            }
        }
    }

    /// Returns Some(User) from Redis cache or None if not found/error.
    async fn get_cached_user(&self, id: Uuid) -> Option<User> {
        let mut conn = self.redis_client.get_multiplexed_async_connection().await.ok()?;
        let cache_key = format!("user:{}", id);

        let cached_json: Option<String> = conn.get(cache_key).await.ok()?;
        if let Some(json) = cached_json {
            match serde_json::from_str(&json) {
                Ok(user) => {
                    info!("Cache hit for user {}", id);
                    Some(user)
                }
                Err(e) => {
                    warn!("Failed to deserialize cached user {}: {}", id, e);
                    None
                }
            }
        } else {
            None
        }
    }

    /// Deletes user from Redis cache. Called on updates/deletes.
    async fn invalidate_cache(&self, id: Uuid) {
        if let Ok(mut conn) = self.redis_client.get_multiplexed_async_connection().await {
            let cache_key = format!("user:{}", id);
            let _: Result<i32, redis::RedisError> = conn.del(cache_key).await;
        }
    }
}

// Implement error conversion for user domain errors
impl FromDomainError<UserDomainError> for AppError {
    fn from_domain_error(resource: &'static str, error: UserDomainError) -> Self {
        match error {
            UserDomainError::InvalidName(msg) => AppError::Validation {
                resource,
                fields: [("name", msg)].into_iter().collect(),
            },
            UserDomainError::InvalidEmail(msg) => AppError::Validation {
                resource,
                fields: [("email", msg)].into_iter().collect(),
            },
        }
    }
}

// Implement error conversion for user repository errors
impl FromRepositoryError<UserRepositoryError> for AppError {
    fn from_repo_error(resource: &'static str, error: UserRepositoryError) -> Self {
        match error {
            UserRepositoryError::NotFound => AppError::NotFound { resource },
            UserRepositoryError::EmailConflict => AppError::Validation {
                resource,
                fields: [("email", "email address already exists".to_string())].into_iter().collect(),
            },
            UserRepositoryError::Internal(_) => AppError::Internal { resource },
        }
    }
}

#[async_trait]
impl UserUsecase for UserService {
    async fn create(&self, req: CreateUserRequest) -> Result<User, AppError> {
        // Validate against user domain rules
        req.validate()
            .map_err(|e| AppError::from_domain_error("users", e))?;

        // Get normalized values for consistency
        let normalized_email = req.normalized_email();
        let trimmed_name = req.trimmed_name();

        // Additional domain-level validation using entity methods
        let temp_user = User {
            id: Uuid::new_v4(),
            name: trimmed_name.clone(),
            email: normalized_email.clone(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        // Use domain method for email structure validation
        if !temp_user.has_valid_email_structure() {
            return Err(AppError::validation_error("users",
                [("email", "email structure is invalid".to_string())].into_iter().collect()));
        }

        // Check for existing user with same email (duplicate prevention)
        if let Ok(Some(_existing_user)) = self.repo.find_by_email(&normalized_email).await {
            return Err(AppError::validation_error("users",
                [("email", "email address already exists".to_string())].into_iter().collect()));
        }

        // Create through user repository
        let mut user = self.repo
            .create(&trimmed_name, &normalized_email)
            .await
            .map_err(|e| AppError::from_repo_error("users", e))?;

        // Use domain method to normalize email after creation
        user.normalize_email();

        // Cache the newly created user
        self.cache_user(&user).await;

        Ok(user)
    }

    async fn get(&self, id: Uuid) -> Result<User, AppError> {
        // Try cache first
        if let Some(cached_user) = self.get_cached_user(id).await {
            return Ok(cached_user);
        }

        // Cache miss - fetch from repository
        match self.repo.find_by_id(id).await {
            Ok(Some(user)) => {
                // Cache the fetched user for future requests
                self.cache_user(&user).await;
                Ok(user)
            }
            Ok(None) => Err(AppError::not_found("users")),
            Err(UserRepositoryError::Internal(_msg)) => {
                // Use the internal error method
                Err(AppError::internal("users"))
            }
            Err(e) => Err(AppError::from_repo_error("users", e)),
        }
    }

    async fn list(&self, params: PaginationParams) -> Result<PaginatedResult<User>, AppError> {
        // Convert to limit/offset for repository
        let (limit, offset) = params.to_limit_offset();

        // Fetch data and get total count
        let users = self.repo
            .list(Some(limit), Some(offset))
            .await
            .map_err(|e| AppError::from_repo_error("users", e))?;

        // For demo, we'll estimate total - in production, repository should provide count
        let total = if users.len() < limit as usize {
            offset + users.len() as i64
        } else {
            // Estimate based on full page - in production, do separate count query
            (params.validated_page() * params.validated_per_page()) + 1
        };

        Ok(PaginatedResult::new(users, total, &params))
    }

    async fn update(&self, id: Uuid, req: UpdateUserRequest) -> Result<User, AppError> {
        // Validate against user domain rules
        req.validate()
            .map_err(|e| AppError::from_domain_error("users", e))?;

        // Check if there are any changes to apply
        if !req.has_changes() {
            // If no changes, just return the existing user
            return self.get(id).await;
        }

        // Get current user to apply domain methods (using strict method for demonstration)
        let mut current_user = match self.repo.get_by_id_strict(id).await {
            Ok(user) => user,
            Err(UserRepositoryError::NotFound) => return Err(AppError::not_found("users")),
            Err(e) => return Err(AppError::from_repo_error("users", e)),
        };

        // Apply updates using domain methods
        if let Some(new_name) = req.trimmed_name() {
            current_user.update_name(new_name);
        }

        if let Some(new_email) = req.normalized_email() {
            // Check for email conflicts before updating
            if let Ok(Some(existing_user)) = self.repo.find_by_email(&new_email).await {
                // Only error if the email belongs to a different user
                if existing_user.id != id {
                    return Err(AppError::validation_error("users",
                        [("email", "email address already exists".to_string())].into_iter().collect()));
                }
            }

            // Use domain method to update email
            current_user.update_email(new_email);
        }

        // Persist the updated user
        let updated_user = self.repo
            .update(
                id,
                req.trimmed_name().as_deref(),
                req.normalized_email().as_deref()
            )
            .await
            .map_err(|e| AppError::from_repo_error("users", e))?
            .ok_or_else(|| AppError::not_found("users"))?;

        // Invalidate cache and update with new data
        self.invalidate_cache(id).await;
        self.cache_user(&updated_user).await;

        Ok(updated_user)
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let deleted = self.repo
            .delete(id)
            .await
            .map_err(|e| AppError::from_repo_error("users", e))?;

        if !deleted {
            return Err(AppError::not_found("users"));
        }

        // Invalidate cache after successful deletion
        self.invalidate_cache(id).await;

        Ok(())
    }
}
