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
