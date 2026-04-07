use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;
use redis::AsyncCommands;
use tracing::{info, warn};

use crate::shared::{AppError, FromDomainError, FromRepositoryError, PaginatedResult, PaginationParams};

use super::dto::{CreateTodoRequest, UpdateTodoRequest};
use super::entity::Todo;
use super::error::TodoDomainError;
use super::repository::{TodoRepository, TodoRepositoryError};
use super::usecase::TodoUsecase;

/// Business logic service for todo domain operations with Redis caching.
///
/// This service sits between the todo use case interface and the todo data access layer,
/// implementing the actual business logic for todo operations. It orchestrates
/// domain validation, repository interactions, caching strategies, and error handling
/// while maintaining separation from HTTP concerns.
///
/// **Domain scope**: This service is specific to the todo domain and handles
/// only todo-related business operations. It contains no references to other
/// domains and focuses exclusively on todo business logic.
///
/// **Architecture role**:
/// - Business logic layer: Implements todo domain operations and workflows
/// - Error conversion: Translates todo domain/repository errors to transport errors
/// - Repository coordination: Orchestrates todo data access operations
/// - Validation orchestration: Ensures todo domain rules are enforced
/// - Caching strategy: Implements read-through cache for todo lookups
///
/// **Caching strategy**:
/// - GET operations: Check Redis cache first, fallback to database
/// - CREATE/UPDATE operations: Write-through to cache after database operation
/// - Cache TTL: 30 minutes for todo data (shorter than users due to frequent updates)
/// - Cache keys: "todo:{id}" format for consistent key naming
///
/// **Design principles**:
/// - Depends on todo repository abstraction, not concrete implementation
/// - Handles cross-cutting concerns like pagination limits and caching
/// - Converts errors at layer boundaries for proper separation
/// - Implements todo use case trait to enable dependency inversion
/// - Uses domain methods for business logic (e.g., is_completed checks)
pub struct TodoService {
    repo: Arc<dyn TodoRepository>,
    redis_client: Arc<redis::Client>,
}

impl TodoService {
    /// Creates a new TodoService with the provided todo repository and Redis client dependencies.
    ///
    /// Takes a todo repository trait object to maintain loose coupling and enable
    /// different storage implementations (PostgreSQL, in-memory, etc.) for todos.
    /// Redis client is used for caching todo data to improve read performance.
    pub fn new(repo: Arc<dyn TodoRepository>, redis_client: Arc<redis::Client>) -> Self {
        Self { repo, redis_client }
    }

    /// Caches a todo in Redis with TTL.
    ///
    /// Stores the todo as JSON with a 30-minute TTL for performance optimization.
    /// Shorter TTL than users since todos are updated more frequently.
    /// Uses multiplexed Redis connection for improved performance.
    async fn cache_todo(&self, todo: &Todo) {
        if let Ok(mut conn) = self.redis_client.get_multiplexed_async_connection().await {
            let cache_key = format!("todo:{}", todo.id);
            let todo_json = match serde_json::to_string(todo) {
                Ok(json) => json,
                Err(e) => {
                    warn!("Failed to serialize todo for cache: {}", e);
                    return;
                }
            };

            let result: Result<(), redis::RedisError> = conn.set_ex(cache_key, todo_json, 1800).await; // 30 min TTL
            if let Err(e) = result {
                warn!("Failed to cache todo {}: {}", todo.id, e);
            } else {
                info!("Cached todo {} for 30 minutes", todo.id);
            }
        }
    }

    /// Retrieves a todo from Redis cache.
    ///
    /// Uses multiplexed connection for better performance and connection reuse.
    async fn get_cached_todo(&self, id: Uuid) -> Option<Todo> {
        let mut conn = self.redis_client.get_multiplexed_async_connection().await.ok()?;
        let cache_key = format!("todo:{}", id);

        let cached_json: Option<String> = conn.get(cache_key).await.ok()?;
        if let Some(json) = cached_json {
            match serde_json::from_str(&json) {
                Ok(todo) => {
                    info!("Cache hit for todo {}", id);
                    Some(todo)
                }
                Err(e) => {
                    warn!("Failed to deserialize cached todo {}: {}", id, e);
                    None
                }
            }
        } else {
            None
        }
    }

    /// Removes a todo from cache.
    ///
    /// Uses multiplexed connection for consistency with other cache operations.
    async fn invalidate_cache(&self, id: Uuid) {
        if let Ok(mut conn) = self.redis_client.get_multiplexed_async_connection().await {
            let cache_key = format!("todo:{}", id);
            let _: Result<i32, redis::RedisError> = conn.del(cache_key).await;
        }
    }

    /// Analyzes completion statistics using domain methods.
    ///
    /// This method demonstrates usage of the Todo::is_completed domain method
    /// for business logic operations that go beyond simple CRUD.
    async fn get_completion_stats(&self, todos: &[Todo]) -> (usize, usize) {
        let completed_count = todos.iter().filter(|todo| todo.is_completed()).count();
        let total_count = todos.len();
        (completed_count, total_count)
    }
}

// Implement error conversion for todo domain errors
impl FromDomainError<TodoDomainError> for AppError {
    fn from_domain_error(resource: &'static str, error: TodoDomainError) -> Self {
        AppError::Validation {
            resource,
            fields: [("title", error.to_string())].into_iter().collect(),
        }
    }
}

// Implement error conversion for todo repository errors
impl FromRepositoryError<TodoRepositoryError> for AppError {
    fn from_repo_error(resource: &'static str, error: TodoRepositoryError) -> Self {
        match error {
            TodoRepositoryError::NotFound => AppError::NotFound { resource },
            TodoRepositoryError::Internal(_) => AppError::Internal { resource },
        }
    }
}

#[async_trait]
impl TodoUsecase for TodoService {
    async fn create(&self, req: CreateTodoRequest) -> Result<Todo, AppError> {
        // Validate against todo domain rules
        req.validate()
            .map_err(|e| AppError::from_domain_error("todos", e))?;

        // Persist through todo repository
        let todo = self.repo
            .create(&req.title)
            .await
            .map_err(|e| AppError::from_repo_error("todos", e))?;

        // Cache the newly created todo
        self.cache_todo(&todo).await;

        Ok(todo)
    }

    async fn list_paginated(&self, params: PaginationParams) -> Result<PaginatedResult<Todo>, AppError> {

        // Fetch data through todo repository
        let (data, total) = self
            .repo
            .list_paginated(params.validated_page(), params.validated_per_page())
            .await
            .map_err(|e| AppError::from_repo_error("todos", e))?;

        // Use domain method to get completion statistics
        let (completed_count, _total_todos) = self.get_completion_stats(&data).await;
        info!("Page {} has {}/{} completed todos", params.validated_page(), completed_count, data.len());

        // Create paginated result using shared structure
        Ok(PaginatedResult::new(data, total, &params))
    }

    async fn get(&self, id: Uuid) -> Result<Todo, AppError> {
        // Try cache first
        if let Some(cached_todo) = self.get_cached_todo(id).await {
            return Ok(cached_todo);
        }

        // Cache miss - fetch from repository using strict method for demonstration
        match self.repo.get_by_id_strict(id).await {
            Ok(todo) => {
                // Cache the fetched todo for future requests
                self.cache_todo(&todo).await;
                Ok(todo)
            }
            Err(TodoRepositoryError::NotFound) => Err(AppError::not_found("todos")),
            Err(e) => Err(AppError::from_repo_error("todos", e)),
        }
    }

    async fn update(&self, id: Uuid, req: UpdateTodoRequest) -> Result<Todo, AppError> {
        // Validate against todo domain rules
        req.validate()
            .map_err(|e| AppError::from_domain_error("todos", e))?;

        // Update through todo repository
        let updated_todo = self.repo
            .update(id, req.title.as_deref(), req.completed)
            .await
            .map_err(|e| AppError::from_repo_error("todos", e))?
            .ok_or_else(|| AppError::not_found("todos"))?;

        // Invalidate cache and update with new data
        self.invalidate_cache(id).await;
        self.cache_todo(&updated_todo).await;

        // Log completion status change using domain method
        if updated_todo.is_completed() {
            info!("Todo {} marked as completed", id);
        } else {
            info!("Todo {} marked as incomplete", id);
        }

        Ok(updated_todo)
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let deleted = self.repo
            .delete(id)
            .await
            .map_err(|e| AppError::from_repo_error("todos", e))?;

        if !deleted {
            return Err(AppError::not_found("todos"));
        }

        // Invalidate cache after successful deletion
        self.invalidate_cache(id).await;

        Ok(())
    }
}
