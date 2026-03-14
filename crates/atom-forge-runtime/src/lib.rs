//! Atom Forge Runtime - Core runtime for Atom Forge
//! Widget tree, signals, rendering pipeline

pub mod error;
pub mod lifecycle;
pub mod plugin;
pub mod renderer;
pub mod signals;
pub mod store;
pub mod theme;
pub mod tokens;
pub mod widget;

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

pub struct StoreRegistry;

impl StoreRegistry {
    pub fn new() -> Self {
        Self
    }
}

pub trait Store: Send + Sync {
    fn name(&self) -> &str;
}

pub struct PersistedStore;
pub struct StoreDevtools;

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

pub trait ForgePlugin: Send + Sync {
    fn name(&self) -> &str;
}

pub struct PluginRegistry;

pub struct ForgeApp;

impl ForgeApp {
    pub fn new() -> Self {
        Self
    }
}

pub struct I18nPlugin;
pub struct AnalyticsPlugin;
pub struct SentryPlugin;
