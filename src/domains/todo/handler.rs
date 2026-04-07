use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::shared::{ApiJson, ApiResponse, AppError, AuthUser, PaginatedResult, PaginationParams};

use super::dto::{CreateTodoRequest, UpdateTodoRequest};
use super::entity::Todo;

/// POST /todos - Creates todo for authenticated user.
/// Requires authentication. Todo is automatically owned by the authenticated user.
pub async fn create_todo(
    State(state): State<crate::app::AppState>,
    auth_user: AuthUser,
    ApiJson(req): ApiJson<CreateTodoRequest>,
) -> Result<ApiResponse<Todo>, AppError> {
    let todo = state.todo_usecase.create(auth_user.user_id, req).await?;
    Ok(ApiResponse::created("todos", "Todo created", todo))
}

/// GET /todos?page=1&per_page=20 - Lists todos for authenticated user only.
/// Requires authentication. Returns only todos owned by the authenticated user.
pub async fn list_todos(
    State(state): State<crate::app::AppState>,
    auth_user: AuthUser,
    Query(params): Query<PaginationParams>,
) -> Result<ApiResponse<PaginatedResult<Todo>>, AppError> {
    let todos = state.todo_usecase.list_paginated(auth_user.user_id, params).await?;
    Ok(ApiResponse::ok("todos", "Todos retrieved", todos))
}

/// GET /todos/{id} - Retrieves todo by ID if owned by authenticated user.
/// Requires authentication. Returns 404 if todo doesn't exist or isn't owned by user.
pub async fn get_todo(
    State(state): State<crate::app::AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Todo>, AppError> {
    let todo = state.todo_usecase.get(id, auth_user.user_id).await?;
    Ok(ApiResponse::ok("todos", "Todo retrieved", todo))
}

/// PATCH /todos/{id} - Updates todo if owned by authenticated user.
/// Requires authentication. Returns 404 if todo doesn't exist or isn't owned by user.
pub async fn update_todo(
    State(state): State<crate::app::AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<UpdateTodoRequest>,
) -> Result<ApiResponse<Todo>, AppError> {
    let todo = state.todo_usecase.update(id, auth_user.user_id, req).await?;
    Ok(ApiResponse::ok("todos", "Todo updated", todo))
}

/// DELETE /todos/{id} - Deletes todo if owned by authenticated user.
/// Requires authentication. Returns 404 if todo doesn't exist or isn't owned by user.
pub async fn delete_todo(
    State(state): State<crate::app::AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<()>, AppError> {
    state.todo_usecase.delete(id, auth_user.user_id).await?;
    Ok(ApiResponse::no_content("todos", "Todo deleted"))
}
