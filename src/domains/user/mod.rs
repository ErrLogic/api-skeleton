/// User domain module containing all user-related business logic and operations.
///
/// This module encapsulates the complete user domain following domain-driven design
/// principles. All user-related code is co-located here to ensure high cohesion
/// and clear domain boundaries. The module is self-contained and has no dependencies
/// on other domains, communicating with the rest of the application only through
/// shared utilities and the defined interfaces.
///
/// **Domain boundaries**: This module handles all aspects of user management:
/// - Entity definitions and business rules (User entity with domain methods)
/// - Data transfer objects for API communication (CreateUserRequest, UpdateUserRequest)
/// - Business rule validation and domain errors (UserDomainError)
/// - Data persistence abstractions and implementations (UserRepository, PgUserRepository)
/// - Business logic orchestration and use case implementations (UserService)
/// - Use case interface definitions (UserUsecase trait)
/// - HTTP request handling and response formatting (user handlers)
/// - Route definitions and HTTP method mappings (user routes)
///
/// **Key differences from Todo domain**:
/// - Email uniqueness enforcement and normalization
/// - More sophisticated validation (email format, name requirements)
/// - PATCH-based partial updates rather than PUT
/// - Pagination support in list operations
/// - Duplicate prevention business logic
/// - Case-insensitive email handling
///
/// **Architecture benefits**:
/// - **Cohesion**: All user-related code is in one place
/// - **Encapsulation**: User business rules are contained within this domain
/// - **Independence**: No dependencies on todo domain or other domains
/// - **Testability**: Complete domain can be tested in isolation
/// - **Maintainability**: Changes to user logic only affect this module
/// - **Scalability**: Additional user features can be added without affecting other domains
///
/// **Module organization**:
/// - `entity`: Core user domain entity and business methods
/// - `dto`: Data transfer objects for API requests/responses with validation
/// - `error`: Domain-specific error types and business rule violations
/// - `repository`: Data persistence abstractions and PostgreSQL implementation
/// - `service`: Business logic implementation and use case orchestration
/// - `usecase`: Abstract interface definitions for user business operations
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
pub use repository::PgUserRepository;
pub use service::UserService;
pub use usecase::UserUsecase;
