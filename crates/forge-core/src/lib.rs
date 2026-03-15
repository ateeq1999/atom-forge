//! forge-core — shared types and error definitions for Atom Forge.
//!
//! This crate has no dependencies on other forge crates and can be used by all
//! layers of the stack without introducing circular dependencies.

pub mod error;
pub mod route;
pub mod status;

pub use error::{DbError, ForgeError, LoaderError, ValidationError};
pub use route::{GuardResult, RouteParams};
pub use status::{NetworkStatus, QueryStatus, TaskStatus};
