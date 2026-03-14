//! Plugin System - Extension system for Atom Forge

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

pub trait ForgePlugin: Send + Sync {
    fn name(&self) -> &str;
    fn install(&self, app: &mut ForgeApp);
}

pub struct ForgeApp {
    stores: Vec<Arc<dyn crate::store::Store>>,
    directives: HashMap<String, Box<dyn Directive>>,
    helpers: HashMap<String, Box<dyn HelperFn>>,
    filters: HashMap<String, Box<dyn FilterFn>>,
    globals: HashMap<String, serde_json::Value>,
    lifecycle_handlers: LifecycleHandlers,
    plugins: Vec<String>,
}

struct LifecycleHandlers {
    on_mount: Vec<Box<dyn Fn(&str) + Send + Sync>>,
    on_unmount: Vec<Box<dyn Fn(&str) + Send + Sync>>,
}

impl ForgeApp {
    pub fn new() -> Self {
        Self {
            stores: Vec::new(),
            directives: HashMap::new(),
            helpers: HashMap::new(),
            filters: HashMap::new(),
            globals: HashMap::new(),
            lifecycle_handlers: LifecycleHandlers {
                on_mount: Vec::new(),
                on_unmount: Vec::new(),
            },
            plugins: Vec::new(),
        }
    }

    pub fn register_store<T: crate::store::Store + 'static>(&mut self, store: T) {
        self.stores.push(Arc::new(store));
    }

    pub fn register_directive(&mut self, name: &str, directive: impl Directive + 'static) {
        self.directives
            .insert(name.to_string(), Box::new(directive));
    }

    pub fn register_helper(&mut self, name: &str, helper: impl HelperFn + 'static) {
        self.helpers.insert(name.to_string(), Box::new(helper));
    }

    pub fn register_filter(&mut self, name: &str, filter: impl FilterFn + 'static) {
        self.filters.insert(name.to_string(), Box::new(filter));
    }

    pub fn provide_global(&mut self, key: &str, value: serde_json::Value) {
        self.globals.insert(key.to_string(), value);
    }

    pub fn on_screen_mount(&mut self, handler: impl Fn(&str) + Send + Sync + 'static) {
        self.lifecycle_handlers.on_mount.push(Box::new(handler));
    }

    pub fn on_screen_unmount(&mut self, handler: impl Fn(&str) + Send + Sync + 'static) {
        self.lifecycle_handlers.on_unmount.push(Box::new(handler));
    }

    pub fn get_store(&self, name: &str) -> Option<Arc<dyn crate::store::Store>> {
        self.stores.iter().find(|s| s.name() == name).cloned()
    }

    pub fn get_directive(&self, name: &str) -> Option<&Box<dyn Directive>> {
        self.directives.get(name)
    }

    pub fn get_helper(&self, name: &str) -> Option<&Box<dyn HelperFn>> {
        self.helpers.get(name)
    }

    pub fn get_filter(&self, name: &str) -> Option<&Box<dyn FilterFn>> {
        self.filters.get(name)
    }

    pub fn get_global(&self, key: &str) -> Option<&serde_json::Value> {
        self.globals.get(key)
    }

    pub fn trigger_mount(&self, screen: &str) {
        for handler in &self.lifecycle_handlers.on_mount {
            handler(screen);
        }
    }

    pub fn trigger_unmount(&self, screen: &str) {
        for handler in &self.lifecycle_handlers.on_unmount {
            handler(screen);
        }
    }

    pub fn plugin(&mut self, plugin: impl ForgePlugin + 'static) {
        let name = plugin.name().to_string();
        plugin.install(self);
        self.plugins.push(name);
    }
}

impl Default for ForgeApp {
    fn default() -> Self {
        Self::new()
    }
}

pub trait Directive: Send + Sync {
    fn name(&self) -> &str;
    fn process(&self, content: &str) -> Result<String, String>;
}

pub trait HelperFn: Send + Sync {
    fn call(&self, args: &[(&str, serde_json::Value)]) -> Result<serde_json::Value, String>;
}

pub trait FilterFn: Send + Sync {
    fn filter(
        &self,
        value: &serde_json::Value,
        args: &[serde_json::Value],
    ) -> Result<serde_json::Value, String>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub dependencies: Vec<String>,
}

pub struct PluginRegistry {
    plugins: HashMap<String, Box<dyn ForgePlugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
        }
    }

    pub fn register(&mut self, plugin: impl ForgePlugin + 'static) {
        self.plugins
            .insert(plugin.name().to_string(), Box::new(plugin));
    }

    pub fn get(&self, name: &str) -> Option<&Box<dyn ForgePlugin>> {
        self.plugins.get(name)
    }

    pub fn list(&self) -> Vec<&str> {
        self.plugins.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub struct I18nPlugin {
    default_locale: String,
    translations: HashMap<String, HashMap<String, String>>,
}

impl I18nPlugin {
    pub fn new(default_locale: &str) -> Self {
        Self {
            default_locale: default_locale.to_string(),
            translations: HashMap::new(),
        }
    }

    pub fn add_translations(&mut self, locale: &str, translations: HashMap<String, String>) {
        self.translations.insert(locale.to_string(), translations);
    }
}

impl ForgePlugin for I18nPlugin {
    fn name(&self) -> &str {
        "i18n"
    }

    fn install(&self, app: &mut ForgeApp) {
        app.register_helper(
            "t",
            TranslationHelper {
                default_locale: self.default_locale.clone(),
                translations: self.translations.clone(),
            },
        );

        app.provide_global("locale", serde_json::json!(self.default_locale));
    }
}

struct TranslationHelper {
    default_locale: String,
    translations: HashMap<String, HashMap<String, String>>,
}

impl HelperFn for TranslationHelper {
    fn call(&self, args: &[(&str, serde_json::Value)]) -> Result<serde_json::Value, String> {
        let key = args
            .iter()
            .find(|(k, _)| *k == "key")
            .map(|(_, v)| v.as_str().unwrap_or(""))
            .unwrap_or("");

        let locale = args
            .iter()
            .find(|(k, _)| *k == "locale")
            .map(|(_, v)| v.as_str().unwrap_or(&self.default_locale))
            .unwrap_or(&self.default_locale);

        let translations = self
            .translations
            .get(locale)
            .or_else(|| self.translations.get(&self.default_locale))
            .ok_or("No translations found")?;

        let value = translations.get(key).unwrap_or(&key);

        Ok(serde_json::json!(value))
    }
}

pub struct AnalyticsPlugin {
    api_key: String,
    endpoint: String,
}

impl AnalyticsPlugin {
    pub fn new(api_key: &str, endpoint: &str) -> Self {
        Self {
            api_key: api_key.to_string(),
            endpoint: endpoint.to_string(),
        }
    }
}

impl ForgePlugin for AnalyticsPlugin {
    fn name(&self) -> &str {
        "analytics"
    }

    fn install(&self, app: &mut ForgeApp) {
        app.on_screen_mount(|screen| {
            println!("[Analytics] Screen viewed: {}", screen);
        });

        app.provide_global(
            "analytics_id",
            serde_json::json!(uuid::Uuid::new_v4().to_string()),
        );
    }
}

pub struct SentryPlugin {
    dsn: String,
}

impl SentryPlugin {
    pub fn new(dsn: &str) -> Self {
        Self {
            dsn: dsn.to_string(),
        }
    }
}

impl ForgePlugin for SentryPlugin {
    fn name(&self) -> &str {
        "sentry"
    }

    fn install(&self, app: &mut ForgeApp) {
        app.provide_global("sentry_dsn", serde_json::json!(self.dsn));
    }
}
