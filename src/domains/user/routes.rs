use axum::routing::get;
use axum::Router;

use super::handler::{create_user, delete_user, get_user, get_user_info, list_users, update_user};

/// User domain routes with public and protected operations.
/// Public: create, get, list. Protected: update, delete (require authentication).
pub fn router() -> Router<crate::app::AppState> {
    Router::new()
        // Collection routes
        .route("/", get(list_users).post(create_user))
        // Individual resource routes
        .route("/:id", get(get_user).patch(update_user).delete(delete_user))
        // Additional info endpoint
        .route("/:id/info", get(get_user_info))
}
