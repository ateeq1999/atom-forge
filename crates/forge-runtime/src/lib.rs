//! Atom Forge Runtime - Core runtime for Atom Forge
//! Widget tree, signals, rendering pipeline

pub mod canvas;
pub mod dragdrop;
pub mod error;
pub mod accessibility;
pub mod i18n;
pub mod lifecycle;
pub mod observability;
pub mod plugin;
pub mod query;
pub mod renderer;
pub mod signals;
pub mod store;
pub mod tasks;
pub mod theme;
pub mod tokens;
pub mod widget;
pub mod window;
pub mod computed;
pub mod painters;

// OS-integration — provided by forge-native
pub use forge_native::{
    Clipboard, ClipboardContent,
    IpcBridge, IpcChannel, IpcMessage, IpcProcess,
    Notification, NotificationManager, NotificationOptions, NotificationPriority,
    PdfDocument, PdfExporter, PdfOptions, PdfOrientation, PdfPaperSize, PdfPage, PdfPageContent,
    PrintJob, PrintJobStatus, PrintManager, PrintOptions, PrintOrientation, PrintPaperSize, PrinterInfo,
    KeyCombo, KeyModifier, ShortcutManager,
    CustomWindowManager, CustomWindowOptions, TitleBarStyle, WindowDecorationsMode,
};

// Developer tooling — provided by forge-devtools
pub use forge_devtools::{
    AnimationInfo, AnimationPanel, AnimationStatus, DevTools, FrameTime,
    HotReloadAction, HotReloader, PerformancePanel, QueryInfo, QueryPanel, StorePanel,
    StoreSnapshot, TypedHotReloader, WidgetInfo, WidgetInspector, WidgetPosition, WidgetSize,
};

// Offline sync — provided by forge-sync
pub use forge_sync::{
    ConflictPolicy, ConflictResolver, ConnectionStatus, Mutation, OfflineManager, SyncConfig,
    SyncConflictPolicy, SyncQueue, parse_sync_config, parse_sync_config_from_forge_toml,
};

pub use theme::{
    parse_theme_config, ColorPalette, ThemeConfig, ThemeManager, ThemeMode,
};

pub use computed::{ComputedProperty, ComputedRegistry};

pub use canvas::{
    Canvas, CanvasManager, Color, PaintCommand, PaintContext, Painter, Point,
};

pub use painters::{HeatMapPainter, IconPainter, SparklinePainter};

pub use dragdrop::{
    DragDropManager, DragEvent, Draggable, DropEffect, Droppable, FileDropHandler, Position,
};

pub use i18n::{I18n, I18nDirective};

pub use window::exports::{
    SystemTray, TrayManager, TrayMenuItem, WindowConfig, WindowController, WindowEvent,
    WindowEventType, WindowHooks, WindowInfo, WindowManager,
};

pub use query::{
    MutationContext, MutationDef, MutationRegistry, QueryCache, QueryContext, QueryDirective,
    QueryKey, QueryRegistry, QueryState, SubscriptionContext,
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
    theme_config: ThemeConfig,
    plugins: Vec<Box<dyn plugin::ForgePlugin>>,
    tray: Option<SystemTray>,
}

impl AtomForge {
    pub fn new() -> Self {
        Self {
            screens_dir: "screens/".into(),
            components_dir: "components/".into(),
            database_url: None,
            theme_config: ThemeConfig::default(),
            plugins: Vec::new(),
            tray: None,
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

    /// Override the theme (e.g. parsed from `forge.toml`).
    pub fn theme(mut self, config: ThemeConfig) -> Self {
        self.theme_config = config;
        self
    }

    /// Install a plugin (called in registration order).
    pub fn plugin(mut self, p: impl plugin::ForgePlugin + 'static) -> Self {
        self.plugins.push(Box::new(p));
        self
    }

    /// Configure the system tray (optional).
    pub fn system_tray(mut self, tray: SystemTray) -> Self {
        self.tray = Some(tray);
        self
    }

    pub async fn run(self) {
        // Initialise plugin registry and install all registered plugins.
        let mut registry = plugin::PluginRegistry::new();
        for p in self.plugins {
            if let Err(e) = registry.register(p) {
                tracing::warn!("Plugin install error: {e}");
            }
        }

        // Initialise theme manager.
        let _theme = ThemeManager::new(self.theme_config);

        // Initialise window controller (with optional tray).
        let _window_ctrl = match self.tray {
            Some(tray) => WindowController::new().with_tray(tray),
            None => WindowController::new(),
        };

        tracing::info!(
            screens = %self.screens_dir,
            components = %self.components_dir,
            "Atom Forge starting"
        );
    }
}

impl Default for AtomForge {
    fn default() -> Self {
        Self::new()
    }
}
