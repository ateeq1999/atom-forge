//! Forge Router - File-based routing

pub mod route;
pub mod loader;
pub mod search_params;

pub use route::{
    watch_and_sync, NavigateDirective, RouteMatch, RouteParams, Router, ScreenChangeEvent,
    ScreenChangeKind, ScreensWatcher,
};
pub use loader::Loader;
pub use search_params::{SearchParams, SearchParamValue};
