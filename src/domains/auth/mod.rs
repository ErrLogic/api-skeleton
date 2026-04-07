/// Auth domain for JWT-based authentication and authorization.
/// Handles login, token refresh, logout with Redis-backed token storage.

pub mod dto;
pub mod handler;
pub mod routes;
pub mod service;
pub mod usecase;

// Re-export key types for convenient access
pub use service::AuthService;
pub use usecase::AuthUsecase;
