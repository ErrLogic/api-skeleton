use axum::routing::{get, post};
use axum::Router;

use super::handler::{create_user, delete_user, get_user, get_user_info, list_users, update_user};

/// User domain route definitions following RESTful API conventions.
///
/// This module defines the HTTP route structure for user-related operations,
/// mapping HTTP methods and URL patterns to appropriate user handler functions.
/// The route structure follows REST principles for intuitive API usage.
///
/// **Domain scope**: These routes are specific to the user domain and handle
/// only user-related HTTP endpoints. They have no knowledge of other domains
/// or cross-cutting HTTP concerns beyond the shared AppState.
///
/// **Architecture role**:
/// - URL structure: Defines the public API interface for user operations
/// - HTTP method mapping: Associates HTTP verbs with appropriate user business operations
/// - Handler binding: Connects routes to user handler functions that implement business logic
/// - Resource organization: Groups all user-related endpoints in a single module
///
/// **REST API Design**:
/// - Collection operations on `/` (list all, create new)
/// - Individual resource operations on `/{id}` (get, update, delete)
/// - HTTP methods match operation semantics (GET=read, POST=create, PATCH=partial update, DELETE=delete)
/// - Consistent URL structure enables predictable API consumption
///
/// **Route Structure:**
/// ```
/// /users
/// ├── GET    /       → list_users (paginated collection with query params)
/// ├── POST   /       → create_user (new user resource)
/// ├── GET    /{id}   → get_user (single user resource)
/// ├── GET    /{id}/info → get_user_info (user info with computed fields)
/// ├── PATCH  /{id}   → update_user (partial update of user resource)
/// └── DELETE /{id}   → delete_user (remove user resource)
/// ```
///
/// **Design differences from Todo domain**:
/// - Uses PATCH instead of PUT for partial updates (more semantically correct)
/// - Includes pagination parameters in list endpoint
/// - Emphasizes email uniqueness in validation responses
/// - Handles user-specific business rules (email normalization, duplicate prevention)
pub fn router() -> Router<crate::app::AppState> {
    Router::new()
        .route("/", post(create_user).get(list_users))
        .route("/:id", get(get_user).patch(update_user).delete(delete_user))
        .route("/:id/info", get(get_user_info))
}
