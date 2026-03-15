//! Atom Forge Runtime - Core runtime for Atom Forge
//! Widget tree, signals, rendering pipeline

pub mod canvas;
pub mod clipboard;
pub mod dragdrop;
pub mod error;
pub mod offline;
pub mod accessibility;
pub mod devtools;
pub mod i18n;
pub mod lifecycle;
pub mod observability;
pub mod plugin;
pub mod renderer;
pub mod signals;
pub mod store;
pub mod tasks;
pub mod theme;
pub mod tokens;
pub mod widget;
pub mod window;
pub mod shortcuts;
pub mod notifications;
pub mod ipc;
pub mod window_decorations;
pub mod print;
pub mod pdf;
pub mod computed;

pub use computed::{ComputedProperty, ComputedRegistry};

pub use print::{PrintJob, PrintJobStatus, PrintManager, PrintOptions, PrintOrientation, PrintPaperSize, PrinterInfo};
pub use pdf::{PdfDocument, PdfExporter, PdfOptions, PdfOrientation, PdfPaperSize, PdfPage, PdfPageContent};

pub use window_decorations::{CustomWindowManager, CustomWindowOptions, TitleBarStyle, WindowDecorationsMode};

pub use ipc::{IpcBridge, IpcChannel, IpcMessage, IpcProcess};

pub use notifications::{Notification, NotificationManager, NotificationOptions, NotificationPriority};

pub use canvas::{
    Canvas, CanvasManager, Color, PaintCommand, PaintContext, Painter, Point,
};

pub use clipboard::{Clipboard, ClipboardContent};

pub use dragdrop::{
    DragDropManager, DragEvent, Draggable, DropEffect, Droppable, FileDropHandler, Position,
};

pub use i18n::{I18n, I18nDirective};

pub use shortcuts::{KeyCombo, KeyModifier, ShortcutManager};

pub use offline::{
    ConflictPolicy, ConflictResolver, Mutation, NetworkStatus, OfflineManager, SyncQueue,
};

pub use store::{
    InMemoryStore, PersistedStore, Persister, Store, StoreBuilder, StoreDevtools, StoreRegistry,
};

#[derive(Debug, Clone)]
pub struct WidgetTree {
    pub root: Option<Widget>,
}

#[derive(Debug, Clone)]
pub enum Widget {
    Text { content: String },
    HStack { children: Vec<Widget> },
    VStack { children: Vec<Widget> },
    Button { label: String },
    Custom(String),
}

#[derive(Debug, Clone)]
pub struct Signal<T> {
    _data: std::marker::PhantomData<T>,
}

impl<T> Signal<T> {
    pub fn new(value: T) -> Self {
        let _ = value;
        Self {
            _data: std::marker::PhantomData,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Computed<T> {
    _data: std::marker::PhantomData<T>,
}

#[derive(Debug, Clone)]
pub struct Effect;

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub colors: ThemeColors,
}

#[derive(Debug, Clone)]
pub struct ThemeColors {
    pub background: String,
    pub foreground: String,
}

pub struct TokenResolver;

impl TokenResolver {
    pub fn resolve(&self, _token: &str) -> Option<String> {
        None
    }
}

pub struct LifecycleManager;

impl LifecycleManager {
    pub fn new() -> Self {
        Self
    }
}

pub enum LifecycleHook {
    Mount,
    Update,
    Unmount,
}

#[derive(Debug)]
pub enum RenderError {
    Unknown(String),
}

pub struct ErrorBoundary;
pub struct ErrorBoundaryRegistry;

/// Re-export prelude for generated code (`use forge_runtime::prelude::*`).
///
/// A single `use forge_runtime::prelude::*` in any Forge source file brings
/// into scope all proc macros, shared error/status types, and core runtime
/// types — no other imports needed.
pub mod prelude {
    // Core runtime types
    pub use crate::{AtomForge, Computed, Effect, Signal, Widget, WidgetTree};

    // Shared types from forge-core
    pub use forge_core::{
        DbError, ForgeError, GuardResult, LoaderError, NetworkStatus, QueryStatus,
        RouteParams, TaskStatus, ValidationError,
    };

    // All proc macros from forge-macros
    pub use forge_macros::{
        forge_animation, forge_e2e, forge_form, forge_guard, forge_loader,
        forge_mutation, forge_painter, forge_plugin, forge_query, forge_seed,
        forge_store, forge_subscription, forge_task, forge_test, forge_validator,
    };
}

/// Application builder — entry point for every Atom Forge app.
pub struct AtomForge {
    screens_dir: String,
    components_dir: String,
    database_url: Option<String>,
}

impl AtomForge {
    pub fn new() -> Self {
        Self {
            screens_dir: "screens/".into(),
            components_dir: "components/".into(),
            database_url: None,
        }
    }

    pub fn screens(mut self, dir: impl Into<String>) -> Self {
        self.screens_dir = dir.into();
        self
    }

    pub fn components(mut self, dir: impl Into<String>) -> Self {
        self.components_dir = dir.into();
        self
    }

    pub fn database(mut self, url: impl Into<String>) -> Self {
        self.database_url = Some(url.into());
        self
    }

    pub async fn run(self) {
        // Runtime entry — initialise widget tree, event loop, and render pipeline.
        // Full implementation wires Atom Engine templates → wgpu render loop.
        println!(
            "Atom Forge starting (screens: {}, components: {})",
            self.screens_dir, self.components_dir
        );
    }
}

impl Default for AtomForge {
    fn default() -> Self {
        Self::new()
    }
}
