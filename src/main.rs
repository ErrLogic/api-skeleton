use std::net::SocketAddr;

use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::app::{Application, AppState};
use crate::infra::{Config, Infra};

mod app;
mod domains;
mod infra;
mod routes;
mod shared;

/// Application entry point implementing the composition root pattern for domain-driven architecture.
///
/// This function orchestrates the complete application startup sequence using
/// domain-driven design principles. It serves as the composition root where all
/// dependency injection occurs, assembling the application's layers in the
/// correct order while maintaining clear domain boundaries and separation of concerns.
///
/// **Domain-Driven Benefits**:
/// Unlike layer-based architectures, this composition root is organized around
/// business domains. Each domain is self-contained and wired independently,
/// allowing for better scalability and maintainability as the application grows.
///
/// **Composition Root Pattern**:
/// The composition root is the single place in an application where dependency
/// injection occurs. It knows about concrete types and wires them together,
/// while domains depend only on abstractions within their boundaries.
///
/// **Startup Sequence**:
/// 1. **Configuration**: Load and validate environment-based settings
/// 2. **Infrastructure**: Initialize external service connections (database, etc.)
/// 3. **Application**: Compose domain services and use cases per domain
/// 4. **HTTP Layer**: Create application state with domain use case access
/// 5. **Server**: Bind to network interface and start serving requests
///
/// **Architecture Benefits**:
/// - **Domain Isolation**: Each domain is wired independently
/// - **Single Responsibility**: Main.rs only orchestrates, doesn't contain business logic
/// - **Fail Fast**: All initialization happens at startup, not during request handling
/// - **Scalability**: Adding new domains only affects the Application layer composition
///
/// **Error Handling**: Any failure during initialization prevents the application
/// from starting, ensuring that runtime requests never encounter uninitialized
/// dependencies or broken infrastructure connections.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    // Load configuration from environment
    let config = Config::from_env()?;
    info!("Configuration loaded successfully");

    // Initialize infrastructure layer
    let infra = Infra::new(&config).await?;
    info!("Infrastructure initialized successfully");

    // Initialize application layer (domain business logic)
    let application = Application::new(&infra);
    info!("Application layer initialized successfully");

    // Create application state with domain use case access
    let state = AppState::new(application, infra);

    // Build router with domain routes and application state
    let app = routes::app(state);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.server.port));
    info!("Starting server on http://{}:{}", config.server.host, config.server.port);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("failed to bind to address");

    axum::serve(listener, app.into_make_service())
        .await
        .expect("server error");

    Ok(())
}
