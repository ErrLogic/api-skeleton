use axum::Router;
use axum::routing::get;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::app::AppState;
use crate::shared::health_check;

/// Creates HTTP router with all domain routes, CORS, and tracing middleware.
/// Routes: /todos/*, /users/*, /health
pub fn app(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        // Domain-specific routes
        .nest("/todos", crate::domains::todo::routes::router())
        .nest("/users", crate::domains::user::routes::router())
        // Future domain routes would be added here:
        // .nest("/auth", crate::domains::auth::routes::router())

        // Shared operational endpoints
        .route("/health", get(health_check))

        // Apply middleware uniformly across all routes
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
