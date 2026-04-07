use axum::extract::{Path, Query, State};
use serde::Deserialize;
use uuid::Uuid;

use crate::domain::{CreateTodoRequest, Todo, UpdateTodoRequest};
use crate::error::AppError;
use crate::extractors::ApiJson;
use crate::response::ApiResponse;
use crate::service::PaginatedResult;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_page")]
    pub page: i64,
    #[serde(default = "default_per_page")]
    pub per_page: i64,
}

fn default_page() -> i64 {
    1
}

fn default_per_page() -> i64 {
    10
}

// POST /todos
pub async fn create_todo(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<CreateTodoRequest>,
) -> Result<ApiResponse<Todo>, AppError> {
    let todo = state.service.create(req).await?;
    Ok(ApiResponse::created("todos", "Todo created", todo))
}

// GET /todos
pub async fn list_todos(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<ApiResponse<PaginatedResult<Todo>>, AppError> {
    let result = state
        .service
        .list_paginated(params.page, params.per_page)
        .await?;
    Ok(ApiResponse::ok("todos", "Todos retrieved", result))
}

// GET /todos/:id
pub async fn get_todo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Todo>, AppError> {
    let todo = state.service.get(id).await?;
    Ok(ApiResponse::ok("todos", "Todo retrieved", todo))
}

// PUT /todos/:id
pub async fn update_todo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<UpdateTodoRequest>,
) -> Result<ApiResponse<Todo>, AppError> {
    let todo = state.service.update(id, req).await?;
    Ok(ApiResponse::ok("todos", "Todo updated", todo))
}

// DELETE /todos/:id
pub async fn delete_todo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<()>, AppError> {
    state.service.delete(id).await?;
    Ok(ApiResponse::no_content("todos", "Todo deleted"))
}
