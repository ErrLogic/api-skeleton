use axum::Router;
use axum::routing::{get, post};

use super::handler::{create_todo, delete_todo, get_todo, list_todos, update_todo};

/// Todo domain route definitions following RESTful API conventions.
///
/// This module defines the HTTP route structure for todo-related operations,
/// mapping HTTP methods and URL patterns to appropriate todo handler functions.
/// The route structure follows REST principles for intuitive API usage.
///
/// **Domain scope**: These routes are specific to the todo domain and handle
/// only todo-related HTTP endpoints. They have no knowledge of other domains
/// or cross-cutting HTTP concerns beyond the shared AppState.
///
/// **Architecture role**:
/// - URL structure: Defines the public API interface for todo operations
/// - HTTP method mapping: Associates HTTP verbs with appropriate todo business operations
/// - Handler binding: Connects routes to todo handler functions that implement business logic
/// - Resource organization: Groups all todo-related endpoints in a single module
///
/// **REST API Design**:
/// - Collection operations on `/` (list all, create new)
/// - Individual resource operations on `/{id}` (get, update, delete)
/// - HTTP methods match operation semantics (GET=read, POST=create, PUT=update, DELETE=delete)
/// - Consistent URL structure enables predictable API consumption
///
/// **Route Structure:**
/// ```
/// /todos
/// ├── GET    /       → list_todos (paginated collection)
/// ├── POST   /       → create_todo (new resource)
/// ├── GET    /{id}   → get_todo (single resource)
/// ├── PUT    /{id}   → update_todo (replace/modify resource)
/// └── DELETE /{id}   → delete_todo (remove resource)
/// ```
pub fn router() -> Router<crate::app::AppState> {
    Router::new()
        .route("/", post(create_todo).get(list_todos))
        .route("/:id", get(get_todo).put(update_todo).delete(delete_todo))
}
