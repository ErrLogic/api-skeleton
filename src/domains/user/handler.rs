use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::shared::{ApiJson, ApiResponse, AppError, PaginatedResult, PaginationParams};

use super::dto::{CreateUserRequest, UpdateUserRequest, UserInfo};
use super::entity::User;


/// Creates a new user.
///
/// **HTTP Layer Responsibility**: This handler bridges HTTP protocol concerns
/// with user business logic, handling request extraction, use case invocation, and
/// response formatting. It depends only on the user use case abstraction, remaining
/// completely unaware of service implementations or data access details.
///
/// **Domain scope**: This handler is specific to user operations and contains
/// no references to other domains or cross-cutting concerns beyond shared HTTP utilities.
///
/// **Architecture role**:
/// - HTTP boundary: Extracts data from HTTP request, formats HTTP response
/// - Use case delegation: Calls user business logic through trait abstraction
/// - Error translation: AppError automatically converts to HTTP status codes
/// - Response formatting: Uses consistent API response structure
///
/// **POST /users**
///
/// # Request Body
/// ```json
/// {
///   "name": "John Doe",
///   "email": "john.doe@example.com"
/// }
/// ```
///
/// # Responses
/// - `201 Created`: User successfully created with generated ID and timestamps
/// - `400 Bad Request`: Validation errors (invalid name/email, duplicate email, etc.)
/// - `500 Internal Server Error`: System failures (database unavailable, etc.)
pub async fn create_user(
    State(state): State<crate::app::AppState>,
    ApiJson(req): ApiJson<CreateUserRequest>,
) -> Result<ApiResponse<User>, AppError> {
    let user = state.user_usecase.create(req).await?;
    Ok(ApiResponse::created("users", "User created successfully", user))
}

/// Retrieves detailed user information including computed fields.
///
/// **HTTP Layer Responsibility**: This handler demonstrates how domain methods
/// can be used to provide enriched API responses. It calls the user business logic
/// and then applies domain methods to compute additional fields like display_name
/// and email validation status.
///
/// **GET /users/{id}/info**
///
/// # Path Parameters
/// - `id`: UUID of the user to retrieve detailed information for
///
/// # Responses
/// - `200 OK`: User info with computed fields returned
/// - `404 Not Found`: No user exists with the specified ID
/// - `400 Bad Request`: Invalid UUID format
/// - `500 Internal Server Error`: System failures
pub async fn get_user_info(
    State(state): State<crate::app::AppState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<UserInfo>, AppError> {
    let user = state.user_usecase.get(id).await?;
    let user_info = UserInfo::from(user);
    Ok(ApiResponse::ok("users", "User info retrieved successfully", user_info))
}
///
/// **HTTP Layer Responsibility**: Extracts UUID from URL path, handles the
/// user business logic call, and provides appropriate HTTP responses for both
/// successful retrieval and not-found cases.
///
/// **GET /users/{id}**
///
/// # Path Parameters
/// - `id`: UUID of the user to retrieve
///
/// # Responses
/// - `200 OK`: User found and returned
/// - `404 Not Found`: No user exists with the specified ID
/// - `400 Bad Request`: Invalid UUID format
/// - `500 Internal Server Error`: System failures
pub async fn get_user(
    State(state): State<crate::app::AppState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<User>, AppError> {
    let user = state.user_usecase.get(id).await?;
    Ok(ApiResponse::ok("users", "User retrieved successfully", user))
}

/// Retrieves a list of users with standardized pagination.
///
/// **HTTP Layer Responsibility**: Extracts pagination parameters from query string,
/// delegates to user business logic for data retrieval, and formats the response
/// with the requested user list using shared pagination components.
///
/// **Uses shared pagination**: This handler uses the standardized pagination
/// parameters and response format that's consistent across all domains.
///
/// **GET /users?page=1&per_page=20**
///
/// # Query Parameters
/// - `page`: Page number (1-based, defaults to 1)
/// - `per_page`: Items per page (defaults to 10, capped at 100 by business logic)
///
/// # Responses
/// - `200 OK`: List of users with pagination metadata (may be empty)
/// - `500 Internal Server Error`: System failures
pub async fn list_users(
    State(state): State<crate::app::AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<ApiResponse<PaginatedResult<User>>, AppError> {
    let users = state.user_usecase.list(params).await?;
    Ok(ApiResponse::ok("users", "Users retrieved successfully", users))
}

/// Updates an existing user with partial changes.
///
/// **HTTP Layer Responsibility**: Extracts user ID from URL and update data
/// from request body, coordinates the update through user business logic, and
/// provides appropriate responses for success, validation errors, and not-found cases.
///
/// **PATCH /users/{id}**
///
/// # Path Parameters
/// - `id`: UUID of the user to update
///
/// # Request Body
/// ```json
/// {
///   "name": "Jane Doe",
///   "email": "jane.doe@newdomain.com"
/// }
/// ```
/// Note: All fields are optional for partial updates.
///
/// # Responses
/// - `200 OK`: User successfully updated
/// - `404 Not Found`: No user exists with the specified ID
/// - `400 Bad Request`: Validation errors (invalid name/email, duplicate email) or invalid UUID
/// - `500 Internal Server Error`: System failures
pub async fn update_user(
    State(state): State<crate::app::AppState>,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<UpdateUserRequest>,
) -> Result<ApiResponse<User>, AppError> {
    let user = state.user_usecase.update(id, req).await?;
    Ok(ApiResponse::ok("users", "User updated successfully", user))
}

/// Deletes a user permanently.
///
/// **HTTP Layer Responsibility**: Extracts user ID from URL, delegates deletion
/// to user business logic, and provides appropriate HTTP responses including 204 No Content
/// for successful deletions and 404 for non-existent users.
///
/// **DELETE /users/{id}**
///
/// # Path Parameters
/// - `id`: UUID of the user to delete
///
/// # Responses
/// - `204 No Content`: User successfully deleted
/// - `404 Not Found`: No user exists with the specified ID
/// - `400 Bad Request`: Invalid UUID format
/// - `500 Internal Server Error`: System failures
///
/// **Note**: In a production system, user deletion might need additional
/// considerations like handling foreign key relationships, soft deletes,
/// or cascade operations for related data.
pub async fn delete_user(
    State(state): State<crate::app::AppState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<()>, AppError> {
    state.user_usecase.delete(id).await?;
    Ok(ApiResponse::no_content("users", "User deleted successfully"))
}
