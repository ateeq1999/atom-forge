//! Top-level error types for Atom Forge.

use thiserror::Error;

/// Top-level error enum covering all Atom Forge subsystems.
#[derive(Debug, Error)]
pub enum ForgeError {
    #[error("database error: {0}")]
    Db(#[from] DbError),

    #[error("loader error: {0}")]
    Loader(#[from] LoaderError),

    #[error("validation error: {0}")]
    Validation(#[from] ValidationError),

    #[error("render error: {0}")]
    Render(String),

    #[error("router error: {0}")]
    Router(String),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

/// Database layer error.
#[derive(Debug, Error, Clone)]
pub enum DbError {
    #[error("query failed: {0}")]
    QueryFailed(String),

    #[error("record not found")]
    NotFound,

    #[error("unique constraint violated: {field}")]
    UniqueViolation { field: String },

    #[error("foreign key constraint violated")]
    ForeignKeyViolation,

    #[error("migration failed: {0}")]
    MigrationFailed(String),

    #[error("connection error: {0}")]
    Connection(String),
}

/// Route loader error — shown in the `@loader` error state.
#[derive(Debug, Error, Clone)]
pub enum LoaderError {
    #[error("not found")]
    NotFound,

    #[error("unauthorized")]
    Unauthorized,

    #[error("database error: {0}")]
    Db(String),

    #[error("{0}")]
    Custom(String),
}

/// Form / input validation error — attached to a specific field.
#[derive(Debug, Error, Clone)]
pub struct ValidationError {
    /// The field name the error applies to (empty = form-level error).
    pub field: String,
    /// Human-readable error message shown in the UI.
    pub message: String,
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.field.is_empty() {
            write!(f, "{}", self.message)
        } else {
            write!(f, "{}: {}", self.field, self.message)
        }
    }
}

impl ValidationError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { field: String::new(), message: message.into() }
    }

    pub fn on_field(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self { field: field.into(), message: message.into() }
    }
}

// Allow anyhow::Error conversion without a full dep on anyhow in forge-core.
// We stub this so other crates that use anyhow can convert freely.
mod anyhow {
    #[derive(Debug)]
    pub struct Error(String);

    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{}", self.0)
        }
    }

    impl std::error::Error for Error {}
}
