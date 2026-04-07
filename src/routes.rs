use axum::Router;
use axum::routing::get;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::app::AppState;
use crate::shared::health_check;

/// Creates HTTP router with public routes, protected routes, and middleware.
/// Public: auth, user creation/viewing. Protected: user updates/deletes, all todos.
pub fn app(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        // Auth routes (public)
        .nest("/auth", crate::domains::auth::routes::router())

        // User routes (mixed public/protected)
        .nest("/users", crate::domains::user::routes::router())

        // Todo routes (all protected)
        .nest("/todos", crate::domains::todo::routes::router())

        // Shared operational endpoints
        .route("/health", get(health_check))

        // Apply middleware uniformly across all routes
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
