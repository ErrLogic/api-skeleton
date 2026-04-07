use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;
use tracing::info;

use crate::shared::{
    AppError, FromDomainError, FromRepositoryError, PaginatedResult, PaginationParams,
    Cache, CacheExt, todo_cache_key, TODO_CACHE_TTL
};

use super::dto::{CreateTodoRequest, UpdateTodoRequest};
use super::entity::Todo;
use super::error::TodoDomainError;
use super::repository::{TodoRepository, TodoRepositoryError};
use super::usecase::TodoUsecase;

/// Todo business logic implementation with caching.
/// Caches todos for 30 minutes using cache abstraction.
/// Cache strategy: read-through on get, write-through on create/update, invalidate on update/delete.
pub struct TodoService {
    repo: Arc<dyn TodoRepository>,
    cache: Arc<dyn Cache + Send + Sync>,
}

impl TodoService {
    /// Creates service with todo repository and cache dependencies.
    pub fn new(repo: Arc<dyn TodoRepository>, cache: Arc<dyn Cache + Send + Sync>) -> Self {
        Self { repo, cache }
    }

    /// Analyzes completion statistics using domain methods.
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
    async fn create(&self, user_id: Uuid, req: CreateTodoRequest) -> Result<Todo, AppError> {
        // Validate against todo domain rules
        req.validate()
            .map_err(|e| AppError::from_domain_error("todos", e))?;

        // Persist through todo repository with user ownership
        let todo = self.repo
            .create(user_id, &req.title)
            .await
            .map_err(|e| AppError::from_repo_error("todos", e))?;

        // Cache the newly created todo
        self.cache.set(&todo_cache_key(todo.id), &todo, TODO_CACHE_TTL).await;

        Ok(todo)
    }

    async fn list_paginated(&self, user_id: Uuid, params: PaginationParams) -> Result<PaginatedResult<Todo>, AppError> {
        // Fetch user-scoped data through todo repository
        let (data, total) = self
            .repo
            .list_paginated(user_id, params.validated_page(), params.validated_per_page())
            .await
            .map_err(|e| AppError::from_repo_error("todos", e))?;

        // Use domain method to get completion statistics
        let (completed_count, _total_todos) = self.get_completion_stats(&data).await;
        info!("User {} page {} has {}/{} completed todos", user_id, params.validated_page(), completed_count, data.len());

        // Create paginated result using shared structure
        Ok(PaginatedResult::new(data, total, &params))
    }

    async fn get(&self, id: Uuid, user_id: Uuid) -> Result<Todo, AppError> {
        // Try cache first
        if let Some(cached_todo) = self.cache.get::<Todo>(&todo_cache_key(id)).await {
            // Verify cached todo belongs to requesting user
            if cached_todo.is_owned_by(user_id) {
                return Ok(cached_todo);
            } else {
                // Invalid ownership - remove from cache and continue to DB lookup
                self.cache.delete(&todo_cache_key(id)).await;
            }
        }

        // Cache miss or ownership mismatch - fetch from repository with user filter
        match self.repo.get_by_id_strict(id, user_id).await {
            Ok(todo) => {
                // Cache the fetched todo for future requests
                self.cache.set(&todo_cache_key(todo.id), &todo, TODO_CACHE_TTL).await;
                Ok(todo)
            }
            Err(TodoRepositoryError::NotFound) => Err(AppError::not_found("todos")),
            Err(e) => Err(AppError::from_repo_error("todos", e)),
        }
    }

    async fn update(&self, id: Uuid, user_id: Uuid, req: UpdateTodoRequest) -> Result<Todo, AppError> {
        // Validate against todo domain rules
        req.validate()
            .map_err(|e| AppError::from_domain_error("todos", e))?;

        // Update through todo repository with user ownership check
        let updated_todo = self.repo
            .update(id, user_id, req.title.as_deref(), req.completed)
            .await
            .map_err(|e| AppError::from_repo_error("todos", e))?
            .ok_or_else(|| AppError::not_found("todos"))?;

        // Invalidate cache and update with new data
        self.cache.delete(&todo_cache_key(id)).await;
        self.cache.set(&todo_cache_key(updated_todo.id), &updated_todo, TODO_CACHE_TTL).await;

        // Log completion status change using domain method
        if updated_todo.is_completed() {
            info!("Todo {} marked as completed by user {}", id, user_id);
        } else {
            info!("Todo {} marked as incomplete by user {}", id, user_id);
        }

        Ok(updated_todo)
    }

    async fn delete(&self, id: Uuid, user_id: Uuid) -> Result<(), AppError> {
        let deleted = self.repo
            .delete(id, user_id)
            .await
            .map_err(|e| AppError::from_repo_error("todos", e))?;

        if !deleted {
            return Err(AppError::not_found("todos"));
        }

        // Invalidate cache after successful deletion
        self.cache.delete(&todo_cache_key(id)).await;

        info!("Todo {} deleted by user {}", id, user_id);

        Ok(())
    }
}
