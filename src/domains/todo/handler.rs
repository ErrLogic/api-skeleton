use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::shared::{ApiJson, ApiResponse, AppError, PaginatedResult, PaginationParams};

use super::dto::{CreateTodoRequest, UpdateTodoRequest};
use super::entity::Todo;


/// Creates a new todo item.
///
/// **HTTP Layer Responsibility**: This handler bridges HTTP protocol concerns
/// with todo business logic, handling request extraction, use case invocation, and
/// response formatting. It depends only on the todo use case abstraction, remaining
/// completely unaware of service implementations or data access details.
///
/// **Domain scope**: This handler is specific to todo operations and contains
/// no references to other domains or cross-cutting concerns beyond shared HTTP utilities.
///
/// **Architecture role**:
/// - HTTP boundary: Extracts data from HTTP request, formats HTTP response
/// - Use case delegation: Calls todo business logic through trait abstraction
/// - Error translation: AppError automatically converts to HTTP status codes
/// - Response formatting: Uses consistent API response structure
///
/// **POST /todos**
///
/// # Request Body
/// ```json
/// {
///   "title": "Complete documentation"
/// }
/// ```
///
/// # Responses
/// - `201 Created`: Todo successfully created with generated ID and timestamps
/// - `400 Bad Request`: Validation errors (empty title, invalid JSON, etc.)
/// - `500 Internal Server Error`: System failures (database unavailable, etc.)
pub async fn create_todo(
    State(state): State<crate::app::AppState>,
    ApiJson(req): ApiJson<CreateTodoRequest>,
) -> Result<ApiResponse<Todo>, AppError> {
    let todo = state.todo_usecase.create(req).await?;
    Ok(ApiResponse::created("todos", "Todo created", todo))
}

/// Retrieves a paginated list of todos.
///
/// **HTTP Layer Responsibility**: Extracts pagination parameters from query string,
/// delegates to todo business logic for data retrieval, and formats the paginated
/// response with metadata for client-side navigation components.
///
/// **Uses shared pagination**: This handler uses the standardized pagination
/// parameters and response format that's consistent across all domains.
///
/// **GET /todos?page=1&per_page=20**
///
/// # Query Parameters
/// - `page`: Page number (1-based, defaults to 1)
/// - `per_page`: Items per page (defaults to 10, capped at 100 by business logic)
///
/// # Responses
/// - `200 OK`: Paginated todos with metadata (total count, page info, navigation flags)
/// - `500 Internal Server Error`: System failures
pub async fn list_todos(
    State(state): State<crate::app::AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<ApiResponse<PaginatedResult<Todo>>, AppError> {
    let result = state.todo_usecase.list_paginated(params).await?;
    Ok(ApiResponse::ok("todos", "Todos retrieved", result))
}

/// Retrieves a specific todo by ID.
///
/// **HTTP Layer Responsibility**: Extracts UUID from URL path, handles the
/// todo business logic call, and provides appropriate HTTP responses for both
/// successful retrieval and not-found cases.
///
/// **GET /todos/{id}**
///
/// # Path Parameters
/// - `id`: UUID of the todo to retrieve
///
/// # Responses
/// - `200 OK`: Todo found and returned
/// - `404 Not Found`: No todo exists with the specified ID
/// - `400 Bad Request`: Invalid UUID format
/// - `500 Internal Server Error`: System failures
pub async fn get_todo(
    State(state): State<crate::app::AppState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Todo>, AppError> {
    let todo = state.todo_usecase.get(id).await?;
    Ok(ApiResponse::ok("todos", "Todo retrieved", todo))
}

/// Updates an existing todo with partial changes.
///
/// **HTTP Layer Responsibility**: Extracts todo ID from URL and update data
/// from request body, coordinates the update through todo business logic, and
/// provides appropriate responses for success, validation errors, and not-found cases.
///
/// **PUT /todos/{id}**
///
/// # Path Parameters
/// - `id`: UUID of the todo to update
///
/// # Request Body
/// ```json
/// {
///   "title": "Updated title",
///   "completed": true
/// }
/// ```
/// Note: All fields are optional for partial updates.
///
/// # Responses
/// - `200 OK`: Todo successfully updated
/// - `404 Not Found`: No todo exists with the specified ID
/// - `400 Bad Request`: Validation errors or invalid UUID
/// - `500 Internal Server Error`: System failures
pub async fn update_todo(
    State(state): State<crate::app::AppState>,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<UpdateTodoRequest>,
) -> Result<ApiResponse<Todo>, AppError> {
    let todo = state.todo_usecase.update(id, req).await?;
    Ok(ApiResponse::ok("todos", "Todo updated", todo))
}

/// Deletes a todo permanently.
///
/// **HTTP Layer Responsibility**: Extracts todo ID from URL, delegates deletion
/// to todo business logic, and provides appropriate HTTP responses including 204 No Content
/// for successful deletions and 404 for non-existent todos.
///
/// **DELETE /todos/{id}**
///
/// # Path Parameters
/// - `id`: UUID of the todo to delete
///
/// # Responses
/// - `204 No Content`: Todo successfully deleted
/// - `404 Not Found`: No todo exists with the specified ID
/// - `400 Bad Request`: Invalid UUID format
/// - `500 Internal Server Error`: System failures
pub async fn delete_todo(
    State(state): State<crate::app::AppState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<()>, AppError> {
    state.todo_usecase.delete(id).await?;
    Ok(ApiResponse::no_content("todos", "Todo deleted"))
}
