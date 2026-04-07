use axum::Router;
use axum::routing::{get, post};

use crate::handler::{create_todo, delete_todo, get_todo, list_todos, update_todo};
use crate::AppState;

/// Todo routes — returns `Router<AppState>` because handlers use `State<AppState>`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(create_todo).get(list_todos))
        .route("/:id", get(get_todo).put(update_todo).delete(delete_todo))
}
