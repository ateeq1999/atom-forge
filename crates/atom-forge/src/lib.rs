//! # atom-forge
//!
//! Full-stack desktop application framework for Rust.
//!
//! ## Quick start
//!
//! ```toml
//! # Cargo.toml
//! [dependencies]
//! atom-forge = "0.1"
//! tokio = { version = "1", features = ["full"] }
//! ```
//!
//! ```rust,no_run
//! // src/main.rs
//! use atom_forge::prelude::*;
//!
//! #[tokio::main]
//! async fn main() {
//!     AtomForge::new()
//!         .screens("screens/")
//!         .components("components/")
//!         .run()
//!         .await;
//! }
//! ```
//!
//! A single `use atom_forge::prelude::*` imports:
//! - [`AtomForge`] application builder
//! - All proc macros: `#[forge_store]`, `#[forge_query]`, `#[forge_form]`, etc.
//! - Shared types: [`DbError`], [`QueryStatus`], [`RouteParams`], etc.

// Re-export the application builder as the primary entry point.
pub use forge_runtime::AtomForge;

// Re-export the full prelude from forge-runtime (which itself re-exports
// forge-core types and forge-macros proc macros).
pub use forge_runtime::prelude;

/// Everything you need to build an Atom Forge application.
///
/// ```rust
/// use atom_forge::prelude::*;
/// ```
pub mod prelude {
    pub use forge_runtime::prelude::*;
}

// Sub-module re-exports for users who want explicit imports.
pub mod core {
    pub use forge_core::*;
}

pub mod macros {
    pub use forge_macros::*;
}

pub mod db {
    pub use forge_db::*;
}

pub mod router {
    pub use forge_router::*;
}

pub mod animate {
    pub use forge_animate::*;
}

pub mod form {
    pub use forge_form::*;
}
