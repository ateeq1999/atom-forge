//! Atom Forge Runtime - Core runtime for Atom Forge
//! Widget tree, signals, rendering pipeline

pub mod widget;
pub mod signals;
pub mod renderer;
pub mod theme;
pub mod tokens;
pub mod store;
pub mod query;
pub mod lifecycle;
pub mod error;
pub mod plugin;
pub mod devtools;

pub use widget::{Widget, WidgetTree};
pub use signals::{Signal, Computed, Effect};
pub use theme::{Theme, ThemeColors};
pub use tokens::TokenResolver;
pub use store::{StoreRegistry, Store, PersistedStore, StoreDevtools};
pub use query::{QueryRegistry, Query, Mutation, QueryCache};
pub use lifecycle::{LifecycleManager, LifecycleHook};
pub use error::{RenderError, ErrorBoundary, ErrorBoundaryRegistry};
pub use plugin::{ForgePlugin, ForgeApp, PluginRegistry, I18nPlugin, AnalyticsPlugin, SentryPlugin};
pub use devtools::{HotReloader, DevTools, StorePanel, QueryPanel, PerformancePanel};
