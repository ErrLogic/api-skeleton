use std::net::SocketAddr;
use std::sync::Arc;

use sqlx::postgres::PgPoolOptions;
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::repository::PgTodoRepository;
use crate::service::TodoService;

mod domain;
mod error;
mod extractors;
mod handler;
mod repository;
mod response;
mod routes;
mod service;
mod validation;

/// Shared HTTP application state — owns service, never exposes infra.
#[derive(Clone)]
pub struct AppState {
    pub service: TodoService,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| {
            "postgresql://postgres:alpine@localhost:5432/todo-api"
                .to_string()
        });

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("failed to connect to postgres");
    info!("Connected to postgres");

    // Wire: infrastructure → repository → service → handler
    let repo = Arc::new(PgTodoRepository::new(pool));
    let service = TodoService::new(repo);
    let state = AppState { service };

    let app = routes::app(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    info!("Listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("failed to bind");
    axum::serve(listener, app).await.expect("server error");

    Ok(())
}
