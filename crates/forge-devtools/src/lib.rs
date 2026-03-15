//! forge-devtools — Developer tooling for Atom Forge
//!
//! Provides hot-reload, widget inspector, store time-travel, query panel,
//! performance profiler, and animation inspector.
//!
//! Enabled automatically in debug builds; opt-in in release via `forge.toml`.

pub mod devtools;

pub use devtools::{
    AnimationInfo, AnimationPanel, AnimationStatus, DevTools, FrameTime,
    HotReloader, PerformancePanel, QueryInfo, QueryPanel, StorePanel,
    StoreSnapshot, WidgetInfo, WidgetInspector, WidgetPosition, WidgetSize,
};
