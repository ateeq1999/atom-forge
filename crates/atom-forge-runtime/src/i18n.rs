//! Internationalization (i18n) plugin

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct I18n {
    current_locale: Arc<RwLock<String>>,
    default_locale: String,
    translations: HashMap<String, HashMap<String, String>>,
    fallback_enabled: bool,
}

impl I18n {
    pub fn new(default_locale: &str) -> Self {
        Self {
            current_locale: Arc::new(RwLock::new(default_locale.to_string())),
            default_locale: default_locale.to_string(),
            translations: HashMap::new(),
            fallback_enabled: true,
        }
    }

    pub fn load_translations(&mut self, locale: &str, translations: HashMap<String, String>) {
        self.translations.insert(locale.to_string(), translations);
    }

    pub fn load_from_toml(&mut self, locale: &str, toml_content: &str) -> Result<(), String> {
        let translations: HashMap<String, String> = toml::from_str(toml_content)
            .map_err(|e| e.to_string())?;
        self.translations.insert(locale.to_string(), translations);
        Ok(())
    }

    pub fn t(&self, key: &str) -> String {
        self.t_with_args(key, &HashMap::new())
    }

    pub fn t_with_args(&self, key: &str, args: &HashMap<String, String>) -> String {
        let locale = futures::executor::block_on(async { self.current_locale.read().await.clone() });
        
        let translation = self.get_translation(&locale, key);
        
        if translation.is_empty() && self.fallback_enabled && locale != self.default_locale {
            self.get_translation(&self.default_locale, key)
        } else {
            translation
        }
    }

    fn get_translation(&self, locale: &str, key: &str) -> String {
        self.translations
            .get(locale)
            .and_then(|t| t.get(key))
            .map(|s| s.clone())
            .unwrap_or_else(|| key.to_string())
    }

    pub fn set_locale(&self, locale: &str) {
        if self.translations.contains_key(locale) {
            let mut current = futures::executor::block_on(async { self.current_locale.write().await });
            *current = locale.to_string();
        }
    }

    pub fn get_locale(&self) -> String {
        futures::executor::block_on(async { self.current_locale.read().await.clone() })
    }

    pub fn detect_system_locale() -> Option<String> {
        sys_locale::get_locale()
    }

    pub fn available_locales(&self) -> Vec<&str> {
        self.translations.keys().map(|s| s.as_str()).collect()
    }

    pub fn pluralize(&self, key: &str, count: i64) -> String {
        let locale = futures::executor::block_on(async { self.current_locale.read().await.clone() });
        
        let plural_key = match count {
            0 => format!("{}.zero", key),
            1 => format!("{}.one", key),
            _ => format!("{}.other", key),
        };
        
        self.get_translation(&locale, &plural_key)
    }
}

pub fn create_i18n_plugin(default_locale: &str) -> impl crate::plugin::ForgePlugin {
    let i18n = I18n::new(default_locale);
    
    struct I18nPluginWrapper {
        i18n: I18n,
    }
    
    impl crate::plugin::ForgePlugin for I18nPluginWrapper {
        fn name(&self) -> &str {
            "i18n"
        }
        
        fn install(&self, app: &mut crate::plugin::ForgeApp) {
            app.provide_global("locale", serde_json::json!(self.i18n.get_locale()));
            
            app.register_helper("t", TranslationHelperWrapper {
                i18n: Arc::new(RwLock::new(self.i18n.clone())),
            });
        }
    }
    
    I18nPluginWrapper { i18n }
}

struct I18nWrapper {
    i18n: I18n,
}

struct TranslationHelperWrapper {
    i18n: Arc<RwLock<I18n>>,
}

impl crate::plugin::HelperFn for TranslationHelperWrapper {
    fn call(&self, args: &[(&str, serde_json::Value)]) -> Result<serde_json::Value, String> {
        let key = args
            .iter()
            .find(|(k, _)| *k == "key")
            .map(|(_, v)| v.as_str().unwrap_or(""))
            .unwrap_or("");
        
        let i18n = futures::executor::block_on(async { self.i18n.read().await });
        let result = i18n.t(key);
        
        Ok(serde_json::json!(result))
    }
}
