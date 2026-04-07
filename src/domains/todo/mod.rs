/// Todo domain module containing all todo-related business logic and operations.
///
/// This module encapsulates the complete todo domain following domain-driven design
/// principles. All todo-related code is co-located here to ensure high cohesion
/// and clear domain boundaries. The module is self-contained and has no dependencies
/// on other domains, communicating with the rest of the application only through
/// shared utilities and the defined interfaces.
///
/// **Domain boundaries**: This module handles all aspects of todo management:
/// - Entity definitions and business rules
/// - Data transfer objects for API communication
/// - Business rule validation and domain errors
/// - Data persistence abstractions and implementations
/// - Business logic orchestration and use case implementations
/// - HTTP request handling and response formatting
/// - Route definitions and HTTP method mappings
///
/// **Architecture benefits**:
/// - **Cohesion**: All todo-related code is in one place
/// - **Encapsulation**: Todo business rules are contained within this domain
/// - **Independence**: No dependencies on other domains
/// - **Testability**: Complete domain can be tested in isolation
/// - **Maintainability**: Changes to todo logic only affect this module
/// - **Scalability**: New domains can be added without affecting todo logic
///
/// **Module organization**:
/// - `entity`: Core todo domain entities and business methods
/// - `dto`: Data transfer objects for API requests/responses
/// - `error`: Domain-specific error types and business rule violations
/// - `repository`: Data persistence abstractions and PostgreSQL implementation
/// - `service`: Business logic implementation and use case orchestration
/// - `usecase`: Abstract interface definitions for todo business operations
/// - `handler`: HTTP request handlers and response formatting
/// - `routes`: HTTP route definitions and method mappings

pub mod dto;
pub mod entity;
pub mod error;
pub mod handler;
pub mod repository;
pub mod routes;
pub mod service;
pub mod usecase;

// Re-export key types for convenient access
pub use repository::PgTodoRepository;
pub use service::TodoService;
pub use usecase::TodoUsecase;
