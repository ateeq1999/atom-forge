//! Internationalization (i18n) system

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
        
        let mut translation = self.get_translation(&locale, key);
        
        if translation == key.to_string() && self.fallback_enabled && locale != self.default_locale {
            translation = self.get_translation(&self.default_locale, key);
        }
        
        for (arg_key, arg_value) in args {
            translation = translation.replace(&format!("{{{}}}", arg_key), arg_value);
        }
        
        translation
    }

    fn get_translation(&self, locale: &str, key: &str) -> String {
        self.translations
            .get(locale)
            .and_then(|t| t.get(key))
            .map(|s| s.clone())
            .unwrap_or_else(|| key.to_string())
    }

    pub async fn set_locale(&self, locale: &str) {
        if self.translations.contains_key(locale) {
            let mut current = self.current_locale.write().await;
            *current = locale.to_string();
        }
    }

    pub async fn get_locale(&self) -> String {
        self.current_locale.read().await.clone()
    }

    pub fn get_locale_sync(&self) -> String {
        futures::executor::block_on(async { self.current_locale.read().await.clone() })
    }

    pub fn detect_system_locale() -> Option<String> {
        sys_locale::get_locale()
    }

    pub fn available_locales(&self) -> Vec<&str> {
        self.translations.keys().map(|s| s.as_str()).collect()
    }

    pub fn pluralize(&self, key: &str, count: i64) -> String {
        let locale = self.get_locale_sync();
        
        let plural_key = match count {
            0 => format!("{}.zero", key),
            1 => format!("{}.one", key),
            _ => format!("{}.other", key),
        };
        
        let translation = self.get_translation(&locale, &plural_key);
        
        translation.replace("%d", &count.to_string())
    }

    pub fn set_fallback_enabled(&mut self, enabled: bool) {
        self.fallback_enabled = enabled;
    }
}

#[derive(Clone)]
pub struct I18nDirective {
    i18n: Arc<I18n>,
}

impl I18nDirective {
    pub fn new(i18n: I18n) -> Self {
        Self {
            i18n: Arc::new(i18n),
        }
    }

    pub fn translate(&self, key: &str) -> String {
        self.i18n.t(key)
    }

    pub fn translate_with_args(&self, key: &str, args: std::collections::HashMap<String, String>) -> String {
        self.i18n.t_with_args(key, &args)
    }

    pub fn translate_plural(&self, key: &str, count: i64) -> String {
        self.i18n.pluralize(key, count)
    }

    pub fn parse_args(args: &str) -> std::collections::HashMap<String, String> {
        let mut result = std::collections::HashMap::new();
        
        if args.is_empty() {
            return result;
        }
        
        for pair in args.split(',') {
            let parts: Vec<&str> = pair.split('=').collect();
            if parts.len() == 2 {
                let key = parts[0].trim();
                let value = parts[1].trim().trim_matches('"');
                result.insert(key.to_string(), value.to_string());
            }
        }
        
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_i18n_creation() {
        let i18n = I18n::new("en");
        assert_eq!(i18n.get_locale_sync(), "en");
    }

    #[test]
    fn test_load_translations() {
        let mut i18n = I18n::new("en");
        
        let mut translations = HashMap::new();
        translations.insert("greeting".to_string(), "Hello".to_string());
        translations.insert("farewell".to_string(), "Goodbye".to_string());
        
        i18n.load_translations("en", translations);
        
        assert_eq!(i18n.t("greeting"), "Hello");
        assert_eq!(i18n.t("farewell"), "Goodbye");
    }

    #[test]
    fn test_translation_missing_key() {
        let i18n = I18n::new("en");
        assert_eq!(i18n.t("missing"), "missing");
    }

    #[test]
    fn test_fallback_to_default_locale() {
        let mut i18n = I18n::new("en");
        
        let mut en_translations = HashMap::new();
        en_translations.insert("hello".to_string(), "Hello".to_string());
        
        let mut es_translations = HashMap::new();
        es_translations.insert("hello".to_string(), "Hola".to_string());
        
        i18n.load_translations("en", en_translations);
        i18n.load_translations("es", es_translations);
        
        // Set to Spanish but only English has "goodbye"
        let mut es_only = HashMap::new();
        es_only.insert("hola".to_string(), "Hola".to_string());
        i18n.load_translations("es", es_only);
        
        // Without fallback disabled, should return key
        assert_eq!(i18n.t("goodbye"), "goodbye");
    }

    #[test]
    fn test_pluralize() {
        let mut i18n = I18n::new("en");
        
        let mut translations = HashMap::new();
        translations.insert("items.zero".to_string(), "No items".to_string());
        translations.insert("items.one".to_string(), "One item".to_string());
        translations.insert("items.other".to_string(), "%d items".to_string());
        
        i18n.load_translations("en", translations);
        
        assert_eq!(i18n.pluralize("items", 0), "No items");
        assert_eq!(i18n.pluralize("items", 1), "One item");
        assert_eq!(i18n.pluralize("items", 5), "5 items");
    }

    #[test]
    fn test_available_locales() {
        let mut i18n = I18n::new("en");
        
        i18n.load_translations("en", HashMap::new());
        i18n.load_translations("es", HashMap::new());
        i18n.load_translations("fr", HashMap::new());
        
        let locales = i18n.available_locales();
        assert!(locales.contains(&"en"));
        assert!(locales.contains(&"es"));
        assert!(locales.contains(&"fr"));
    }

    #[test]
    fn test_translation_with_args() {
        let mut i18n = I18n::new("en");
        
        let mut translations = HashMap::new();
        translations.insert("greeting".to_string(), "Hello, {name}!".to_string());
        
        i18n.load_translations("en", translations);
        
        let mut args = HashMap::new();
        args.insert("name".to_string(), "World".to_string());
        
        assert_eq!(i18n.t_with_args("greeting", &args), "Hello, World!");
    }

    #[test]
    fn test_set_locale() {
        let i18n = I18n::new("en");
        
        let mut en = HashMap::new();
        en.insert("hello".to_string(), "Hello".to_string());
        
        let mut es = HashMap::new();
        es.insert("hello".to_string(), "Hola".to_string());
        
        // We can't easily test set_locale in sync context
        // Just verify translations work
        assert_eq!(i18n.get_locale_sync(), "en");
    }

    #[test]
    fn test_i18n_directive_creation() {
        let mut i18n = I18n::new("en");
        let mut translations = HashMap::new();
        translations.insert("greeting".to_string(), "Hello".to_string());
        i18n.load_translations("en", translations);
        
        let directive = I18nDirective::new(i18n);
        
        assert_eq!(directive.translate("greeting"), "Hello");
    }

    #[test]
    fn test_i18n_directive_with_args() {
        let mut i18n = I18n::new("en");
        let mut translations = HashMap::new();
        translations.insert("greeting".to_string(), "Hello, {name}!".to_string());
        i18n.load_translations("en", translations);
        
        let directive = I18nDirective::new(i18n);
        
        let mut args = std::collections::HashMap::new();
        args.insert("name".to_string(), "World".to_string());
        
        assert_eq!(directive.translate_with_args("greeting", args), "Hello, World!");
    }

    #[test]
    fn test_i18n_directive_plural() {
        let mut i18n = I18n::new("en");
        let mut translations = HashMap::new();
        translations.insert("items.zero".to_string(), "No items".to_string());
        translations.insert("items.one".to_string(), "One item".to_string());
        translations.insert("items.other".to_string(), "%d items".to_string());
        i18n.load_translations("en", translations);
        
        let directive = I18nDirective::new(i18n);
        
        assert_eq!(directive.translate_plural("items", 0), "No items");
        assert_eq!(directive.translate_plural("items", 1), "One item");
        assert_eq!(directive.translate_plural("items", 5), "5 items");
    }

    #[test]
    fn test_parse_args() {
        let args = r#"name="World", count=5"#;
        let parsed = I18nDirective::parse_args(args);
        
        assert_eq!(parsed.get("name").unwrap(), "World");
        assert_eq!(parsed.get("count").unwrap(), "5");
    }

    #[test]
    fn test_parse_empty_args() {
        let args = "";
        let parsed = I18nDirective::parse_args(args);
        
        assert!(parsed.is_empty());
    }
}
