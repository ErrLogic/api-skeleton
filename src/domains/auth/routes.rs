use axum::routing::post;
use axum::Router;

use super::handler::{login, logout, refresh_token};

/// Auth domain routes for authentication operations.
/// All endpoints are public but require valid credentials.
pub fn router() -> Router<crate::app::AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/refresh", post(refresh_token))
        .route("/logout", post(logout))
}
