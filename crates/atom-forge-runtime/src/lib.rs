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
pub mod i18n;
pub mod tasks;
pub mod window;
pub mod accessibility;
pub mod dragdrop;
pub mod canvas;
pub mod offline;
pub mod observability;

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
pub use i18n::I18n;
pub use tasks::{Task, TaskQueue, TaskStatus, TaskProgressReporter, CancellationToken};
pub use window::{WindowConfig, WindowManager, SystemTray, TrayMenuItem, WindowEvent, WindowEventType};
pub use accessibility::{AccessibilityNode, AccessibilityTree, Role, AriaAttributesData, FocusTrap};
pub use dragdrop::{DragEvent, DragKind, Position, DropEffect, Draggable, Droppable, DragDropManager};
pub use canvas::{Canvas, PaintContext, PaintCommand, Color, Point, Painter, CanvasManager};
pub use offline::{Mutation, SyncQueue, ConflictPolicy, ConflictResolver, NetworkStatus, ConnectionType, OfflineManager};
pub use observability::{Logger, LogLevel, LogFormat, Metrics, MetricsExporter, HistogramStats};
