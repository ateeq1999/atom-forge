//! Plugin system for Atom Forge

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::i18n::{I18n, I18nDirective};

pub trait ForgePlugin: Send + Sync {
    fn name(&self) -> &str;
    fn install(&self, app: &mut ForgeApp) -> Result<(), PluginError>;
}

#[derive(Debug)]
pub enum PluginError {
    AlreadyRegistered(String),
    NotFound(String),
    InstallationFailed(String),
}

impl std::fmt::Display for PluginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PluginError::AlreadyRegistered(name) => {
                write!(f, "Plugin '{}' is already registered", name)
            }
            PluginError::NotFound(name) => write!(f, "Plugin '{}' not found", name),
            PluginError::InstallationFailed(msg) => {
                write!(f, "Plugin installation failed: {}", msg)
            }
        }
    }
}

impl std::error::Error for PluginError {}

pub struct ForgeApp {
    stores: HashMap<String, Arc<dyn std::any::Any>>,
    directives: HashMap<String, Box<dyn Fn(&str) -> String + Send + Sync>>,
    helpers:
        HashMap<String, Box<dyn Fn(&str, &serde_json::Value) -> serde_json::Value + Send + Sync>>,
    filters: HashMap<String, Box<dyn Fn(&serde_json::Value) -> serde_json::Value + Send + Sync>>,
    mount_hooks: Vec<Box<dyn Fn(&str) + Send + Sync>>,
    unmount_hooks: Vec<Box<dyn Fn(&str) + Send + Sync>>,
    globals: HashMap<String, serde_json::Value>,
}

impl ForgeApp {
    pub fn new() -> Self {
        Self {
            stores: HashMap::new(),
            directives: HashMap::new(),
            helpers: HashMap::new(),
            filters: HashMap::new(),
            mount_hooks: Vec::new(),
            unmount_hooks: Vec::new(),
            globals: HashMap::new(),
        }
    }

    pub fn register_store<T: Clone + 'static>(&mut self, name: &str, store: Arc<T>) {
        self.stores
            .insert(name.to_string(), store as Arc<dyn std::any::Any>);
    }

    pub fn get_store<T: Clone + 'static>(&self, name: &str) -> Option<Arc<T>> {
        self.stores
            .get(name)
            .and_then(|s| s.downcast_ref::<T>())
            .map(|s| Arc::new(s.clone()))
    }

    pub fn register_directive<F>(&mut self, name: &str, handler: F)
    where
        F: Fn(&str) -> String + Send + Sync + 'static,
    {
        self.directives.insert(name.to_string(), Box::new(handler));
    }

    pub fn register_helper<F>(&mut self, name: &str, helper: F)
    where
        F: Fn(&str, &serde_json::Value) -> serde_json::Value + Send + Sync + 'static,
    {
        self.helpers.insert(name.to_string(), Box::new(helper));
    }

    pub fn register_filter<F>(&mut self, name: &str, filter: F)
    where
        F: Fn(&serde_json::Value) -> serde_json::Value + Send + Sync + 'static,
    {
        self.filters.insert(name.to_string(), Box::new(filter));
    }

    pub fn on_screen_mount<F>(&mut self, hook: F)
    where
        F: Fn(&str) + Send + Sync + 'static,
    {
        self.mount_hooks.push(Box::new(hook));
    }

    pub fn on_screen_unmount<F>(&mut self, hook: F)
    where
        F: Fn(&str) + Send + Sync + 'static,
    {
        self.unmount_hooks.push(Box::new(hook));
    }

    pub fn provide_global(&mut self, key: &str, value: serde_json::Value) {
        self.globals.insert(key.to_string(), value);
    }

    pub fn get_global(&self, key: &str) -> Option<&serde_json::Value> {
        self.globals.get(key)
    }

    pub fn trigger_mount(&self, screen: &str) {
        for hook in &self.mount_hooks {
            hook(screen);
        }
    }

    pub fn trigger_unmount(&self, screen: &str) {
        for hook in &self.unmount_hooks {
            hook(screen);
        }
    }
}

impl Default for ForgeApp {
    fn default() -> Self {
        Self::new()
    }
}

pub struct PluginRegistry {
    plugins: HashMap<String, Box<dyn ForgePlugin>>,
    app: RwLock<ForgeApp>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
            app: RwLock::new(ForgeApp::new()),
        }
    }

    pub fn register(&mut self, plugin: Box<dyn ForgePlugin>) -> Result<(), PluginError> {
        let name = plugin.name().to_string();

        if self.plugins.contains_key(&name) {
            return Err(PluginError::AlreadyRegistered(name));
        }

        let mut app = self.app.write().unwrap();

        plugin
            .install(&mut app)
            .map_err(|e| PluginError::InstallationFailed(e.to_string()))?;

        self.plugins.insert(name, plugin);

        Ok(())
    }

    pub fn get_app(&self) -> std::sync::RwLockReadGuard<'_, ForgeApp> {
        self.app.read().unwrap()
    }

    pub fn list_plugins(&self) -> Vec<String> {
        self.plugins.keys().cloned().collect()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub struct I18nPlugin {
    default_locale: String,
}

impl I18nPlugin {
    pub fn new(default_locale: &str) -> Self {
        Self {
            default_locale: default_locale.to_string(),
        }
    }

    pub fn load_translations(
        &self,
        i18n: &mut I18n,
        locale: &str,
        translations: HashMap<String, String>,
    ) {
        i18n.load_translations(locale, translations);
    }

    pub fn load_translations_from_toml(
        &self,
        i18n: &mut I18n,
        locale: &str,
        toml_content: &str,
    ) -> Result<(), String> {
        i18n.load_from_toml(locale, toml_content)
    }
}

impl ForgePlugin for I18nPlugin {
    fn name(&self) -> &str {
        "i18n"
    }

    fn install(&self, app: &mut ForgeApp) -> Result<(), PluginError> {
        let i18n = I18n::new(&self.default_locale);
        let directive = I18nDirective::new(i18n);

        let directive_clone = directive.clone();
        app.register_directive("t", move |key: &str| directive_clone.translate(key));

        app.stores.insert(
            "i18n".to_string(),
            Arc::new(directive) as Arc<dyn std::any::Any>,
        );

        Ok(())
    }
}

// ---------------------------------------------------------------------------
// First-party plugin stubs
// ---------------------------------------------------------------------------

/// Stub Sentry plugin — captures panics, errors, and breadcrumbs via
/// the Sentry Rust SDK (not yet wired; extend when the `sentry` crate is added).
///
/// ```rust,ignore
/// AtomForge::new()
///     .plugin(SentryPlugin::new("https://key@sentry.io/123"))
///     .run()
///     .await;
/// ```
pub struct SentryPlugin {
    /// Sentry DSN string.
    pub dsn: String,
    /// Release identifier (defaults to `env!("CARGO_PKG_VERSION")`).
    pub release: Option<String>,
    /// Environment name (`"production"`, `"staging"`, …).
    pub environment: Option<String>,
    /// Sample rate for performance tracing (0.0–1.0).
    pub traces_sample_rate: f32,
}

impl SentryPlugin {
    pub fn new(dsn: impl Into<String>) -> Self {
        Self {
            dsn: dsn.into(),
            release: None,
            environment: None,
            traces_sample_rate: 0.1,
        }
    }

    pub fn release(mut self, release: impl Into<String>) -> Self {
        self.release = Some(release.into());
        self
    }

    pub fn environment(mut self, env: impl Into<String>) -> Self {
        self.environment = Some(env.into());
        self
    }

    pub fn traces_sample_rate(mut self, rate: f32) -> Self {
        self.traces_sample_rate = rate.clamp(0.0, 1.0);
        self
    }

    /// Capture a message at the given level.  No-op until the `sentry` crate is wired.
    pub fn capture_message(&self, msg: &str, level: SentryLevel) {
        tracing::debug!("[sentry] {:?}: {}", level, msg);
    }

    /// Capture an error.  No-op until the `sentry` crate is wired.
    pub fn capture_error(&self, error: &dyn std::error::Error) {
        tracing::error!("[sentry] {}", error);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SentryLevel {
    Debug,
    Info,
    Warning,
    Error,
    Fatal,
}

impl ForgePlugin for SentryPlugin {
    fn name(&self) -> &str {
        "sentry"
    }

    fn install(&self, app: &mut ForgeApp) -> Result<(), PluginError> {
        // Expose DSN as a global so other plugins can read it.
        app.provide_global(
            "sentry_dsn",
            serde_json::Value::String(self.dsn.clone()),
        );
        app.provide_global(
            "sentry_environment",
            serde_json::Value::String(
                self.environment.clone().unwrap_or_else(|| "production".into()),
            ),
        );
        tracing::info!(dsn = %self.dsn, "Sentry plugin installed (stub)");
        Ok(())
    }
}

// ---------------------------------------------------------------------------

/// Stub analytics plugin — tracks screen views and custom events.
///
/// ```rust,ignore
/// AtomForge::new()
///     .plugin(AnalyticsPlugin::new("MY_API_KEY"))
///     .run()
///     .await;
/// ```
pub struct AnalyticsPlugin {
    pub api_key: String,
    pub endpoint: String,
    pub batch_size: usize,
}

impl AnalyticsPlugin {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            endpoint: "https://analytics.example.com/collect".to_string(),
            batch_size: 20,
        }
    }

    pub fn endpoint(mut self, url: impl Into<String>) -> Self {
        self.endpoint = url.into();
        self
    }

    pub fn batch_size(mut self, size: usize) -> Self {
        self.batch_size = size;
        self
    }

    /// Track a custom event.  No-op until the HTTP layer is wired.
    pub fn track(&self, event: &str, properties: serde_json::Value) {
        tracing::debug!("[analytics] event={} props={}", event, properties);
    }

    /// Track a screen/page view.
    pub fn track_screen(&self, screen: &str) {
        self.track("screen_view", serde_json::json!({ "screen": screen }));
    }
}

impl ForgePlugin for AnalyticsPlugin {
    fn name(&self) -> &str {
        "analytics"
    }

    fn install(&self, app: &mut ForgeApp) -> Result<(), PluginError> {
        let api_key = self.api_key.clone();

        // Register an on-mount hook that fires a screen_view event.
        app.on_screen_mount(move |screen| {
            tracing::debug!("[analytics] screen_view key={} screen={}", api_key, screen);
        });

        app.provide_global(
            "analytics_endpoint",
            serde_json::Value::String(self.endpoint.clone()),
        );

        tracing::info!(endpoint = %self.endpoint, "Analytics plugin installed (stub)");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_forge_app_creation() {
        let app = ForgeApp::new();
        assert!(app.stores.is_empty());
        assert!(app.directives.is_empty());
        assert!(app.globals.is_empty());
    }

    #[test]
    fn test_register_store() {
        let mut app = ForgeApp::new();
        let store = Arc::new(42i32);
        app.register_store("counter", store);

        let retrieved: Option<Arc<i32>> = app.get_store("counter");
        assert!(retrieved.is_some());
        assert_eq!(*retrieved.unwrap(), 42);
    }

    #[test]
    fn test_register_directive() {
        let mut app = ForgeApp::new();
        app.register_directive("uppercase", |s| s.to_uppercase());

        let handler = app.directives.get("uppercase").unwrap();
        assert_eq!(handler("hello"), "HELLO");
    }

    #[test]
    fn test_register_helper() {
        let mut app = ForgeApp::new();
        app.register_helper("greet", |name, _| {
            serde_json::Value::String(format!("Hello, {}!", name))
        });

        let helper = app.helpers.get("greet").unwrap();
        let result = helper("World", &serde_json::Value::Null);
        assert_eq!(
            result,
            serde_json::Value::String("Hello, World!".to_string())
        );
    }

    #[test]
    fn test_register_filter() {
        let mut app = ForgeApp::new();
        app.register_filter("double", |v| {
            if let Some(n) = v.as_i64() {
                serde_json::Value::Number(serde_json::Number::from(n * 2))
            } else {
                v.clone()
            }
        });

        let filter = app.filters.get("double").unwrap();
        let result = filter(&serde_json::Value::Number(serde_json::Number::from(5)));
        assert_eq!(
            result,
            serde_json::Value::Number(serde_json::Number::from(10))
        );
    }

    #[test]
    fn test_provide_global() {
        let mut app = ForgeApp::new();
        app.provide_global("version", serde_json::Value::String("1.0.0".to_string()));

        let version = app.get_global("version").unwrap();
        assert_eq!(version, "1.0.0");
    }

    #[test]
    fn test_plugin_registry() {
        let mut registry = PluginRegistry::new();

        struct TestPlugin;

        impl ForgePlugin for TestPlugin {
            fn name(&self) -> &str {
                "test"
            }
            fn install(&self, app: &mut ForgeApp) -> Result<(), PluginError> {
                app.provide_global("from_plugin", serde_json::Value::Bool(true));
                Ok(())
            }
        }

        registry.register(Box::new(TestPlugin)).unwrap();

        let app = registry.get_app();
        let global = app.get_global("from_plugin").unwrap();
        assert_eq!(global, &serde_json::Value::Bool(true));
    }

    #[test]
    fn test_mount_unmount_hooks() {
        let mut app = ForgeApp::new();

        let mount_called = Arc::new(RwLock::new(false));
        let unmount_called = Arc::new(RwLock::new(false));

        let mount_clone = mount_called.clone();
        let unmount_clone = unmount_called.clone();

        app.on_screen_mount(move |_| {
            *mount_clone.write().unwrap() = true;
        });

        app.on_screen_unmount(move |_| {
            *unmount_clone.write().unwrap() = true;
        });

        app.trigger_mount("/home");
        assert!(*mount_called.read().unwrap());

        app.trigger_unmount("/home");
        assert!(*unmount_called.read().unwrap());
    }

    #[test]
    fn test_i18n_plugin() {
        let plugin = I18nPlugin::new("en");

        let mut app = ForgeApp::new();
        plugin.install(&mut app).unwrap();

        assert!(app.directives.contains_key("t"));

        let directive = app.directives.get("t").unwrap();
        assert_eq!(directive("hello"), "hello");
    }

    #[test]
    fn test_i18n_plugin_with_translations() {
        use crate::i18n::I18n;
        use std::collections::HashMap;

        let plugin = I18nPlugin::new("en");

        let mut app = ForgeApp::new();
        plugin.install(&mut app).unwrap();

        let mut translations = HashMap::new();
        translations.insert("hello".to_string(), "Hello".to_string());

        let mut i18n = I18n::new("en");
        i18n.load_translations("en", translations);
        let directive = crate::i18n::I18nDirective::new(i18n);

        assert_eq!(directive.translate("hello"), "Hello");
    }

    #[test]
    fn test_sentry_plugin_install() {
        let plugin = SentryPlugin::new("https://key@sentry.io/123");

        let mut app = ForgeApp::new();
        plugin.install(&mut app).unwrap();

        let dsn = app.get_global("sentry_dsn").unwrap();
        assert_eq!(dsn, "https://key@sentry.io/123");

        let env = app.get_global("sentry_environment").unwrap();
        assert_eq!(env, "production");
    }

    #[test]
    fn test_sentry_plugin_builder() {
        let plugin = SentryPlugin::new("https://key@sentry.io/123")
            .release("1.2.3")
            .environment("staging")
            .traces_sample_rate(0.5);

        assert_eq!(plugin.release.unwrap(), "1.2.3");
        assert_eq!(plugin.environment.unwrap(), "staging");
        assert!((plugin.traces_sample_rate - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_sentry_traces_sample_rate_clamped() {
        let p = SentryPlugin::new("dsn").traces_sample_rate(2.0);
        assert_eq!(p.traces_sample_rate, 1.0);
        let p2 = SentryPlugin::new("dsn").traces_sample_rate(-1.0);
        assert_eq!(p2.traces_sample_rate, 0.0);
    }

    #[test]
    fn test_analytics_plugin_install() {
        let plugin = AnalyticsPlugin::new("TEST_KEY");

        let mut app = ForgeApp::new();
        plugin.install(&mut app).unwrap();

        let endpoint = app.get_global("analytics_endpoint").unwrap();
        assert_eq!(endpoint, "https://analytics.example.com/collect");
    }

    #[test]
    fn test_analytics_plugin_builder() {
        let plugin = AnalyticsPlugin::new("KEY")
            .endpoint("https://custom.example.com")
            .batch_size(50);

        assert_eq!(plugin.endpoint, "https://custom.example.com");
        assert_eq!(plugin.batch_size, 50);
    }

    #[test]
    fn test_analytics_plugin_name() {
        let plugin = AnalyticsPlugin::new("KEY");
        assert_eq!(plugin.name(), "analytics");
    }

    #[test]
    fn test_sentry_plugin_name() {
        let plugin = SentryPlugin::new("dsn");
        assert_eq!(plugin.name(), "sentry");
    }
}
