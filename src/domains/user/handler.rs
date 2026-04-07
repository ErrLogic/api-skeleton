use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::shared::{ApiJson, ApiResponse, AppError, AuthUser, PaginatedResult, PaginationParams};

use super::dto::{CreateUserRequest, UpdateUserRequest, UserInfo};
use super::entity::User;


/// POST /users - Creates user with name and email validation.
/// Returns 201 with User on success, 400 on validation errors, 500 on system failures.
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

/// GET /users/{id} - Retrieves user by UUID.
/// Returns 200 with User, 404 if not found, 400 for invalid UUID.
pub async fn get_user(
    State(state): State<crate::app::AppState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<User>, AppError> {
    let user = state.user_usecase.get(id).await?;
    Ok(ApiResponse::ok("users", "User retrieved successfully", user))
}

/// GET /users?page=1&per_page=20 - Lists users with pagination.
/// Returns 200 with paginated users, defaults page=1, per_page=10, max=100.
pub async fn list_users(
    State(state): State<crate::app::AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<ApiResponse<PaginatedResult<User>>, AppError> {
    let users = state.user_usecase.list(params).await?;
    Ok(ApiResponse::ok("users", "Users retrieved successfully", users))
}

/// PATCH /users/{id} - Updates user with optional name/email fields.
/// PROTECTED - Requires authentication and only allows self-updates.
pub async fn update_user(
    State(state): State<crate::app::AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<UpdateUserRequest>,
) -> Result<ApiResponse<User>, AppError> {
    let user = state.user_usecase.update(id, req, auth_user.user_id).await?;
    Ok(ApiResponse::ok("users", "User updated successfully", user))
}

/// DELETE /users/{id} - Deletes user permanently.
/// PROTECTED - Requires authentication and only allows self-deletion.
pub async fn delete_user(
    State(state): State<crate::app::AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<()>, AppError> {
    state.user_usecase.delete(id, auth_user.user_id).await?;
    Ok(ApiResponse::no_content("users", "User deleted successfully"))
}
