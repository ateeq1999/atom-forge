//! Global Keyboard Shortcuts API for Atom Forge

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum KeyModifier {
    Ctrl,
    Alt,
    Shift,
    Meta,
    Super,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KeyCombo {
    pub key: String,
    pub modifiers: Vec<KeyModifier>,
}

impl KeyCombo {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            modifiers: Vec::new(),
        }
    }

    pub fn with_ctrl(mut self) -> Self {
        self.modifiers.push(KeyModifier::Ctrl);
        self
    }

    pub fn with_alt(mut self) -> Self {
        self.modifiers.push(KeyModifier::Alt);
        self
    }

    pub fn with_shift(mut self) -> Self {
        self.modifiers.push(KeyModifier::Shift);
        self
    }

    pub fn with_meta(mut self) -> Self {
        self.modifiers.push(KeyModifier::Meta);
        self
    }

    pub fn with_super(mut self) -> Self {
        self.modifiers.push(KeyModifier::Super);
        self
    }

    pub fn matches(&self, key: &str, modifiers: &[KeyModifier]) -> bool {
        if self.key.to_lowercase() != key.to_lowercase() {
            return false;
        }
        
        let mut self_mods = self.modifiers.clone();
        self_mods.sort();
        
        let mut check_mods = modifiers.to_vec();
        check_mods.sort();
        
        self_mods == check_mods
    }

    pub fn to_string(&self) -> String {
        let mut parts = Vec::new();
        
        for modifier in &self.modifiers {
            match modifier {
                KeyModifier::Ctrl => parts.push("Ctrl"),
                KeyModifier::Alt => parts.push("Alt"),
                KeyModifier::Shift => parts.push("Shift"),
                KeyModifier::Meta => parts.push("Meta"),
                KeyModifier::Super => parts.push("Super"),
            }
        }
        
        parts.push(&self.key);
        
        parts.join("+")
    }
}

impl std::fmt::Display for KeyCombo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[derive(Clone)]
pub struct ShortcutHandler {
    callback: Arc<dyn Fn() + Send + Sync>,
    description: String,
    combo: KeyCombo,
}

pub struct ShortcutManager {
    shortcuts: Arc<RwLock<HashMap<String, ShortcutHandler>>>,
    enabled: Arc<RwLock<bool>>,
}

impl ShortcutManager {
    pub fn new() -> Self {
        Self {
            shortcuts: Arc::new(RwLock::new(HashMap::new())),
            enabled: Arc::new(RwLock::new(true)),
        }
    }

    pub async fn register<F>(&self, id: impl Into<String>, combo: KeyCombo, description: impl Into<String>, handler: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        let id = id.into();
        let description = description.into();
        
        let mut shortcuts = self.shortcuts.write().await;
        shortcuts.insert(id, ShortcutHandler {
            callback: Arc::new(handler),
            description,
            combo,
        });
    }

    pub async fn unregister(&self, id: &str) {
        let mut shortcuts = self.shortcuts.write().await;
        shortcuts.remove(id);
    }

    pub async fn trigger(&self, id: &str) -> bool {
        let shortcuts = self.shortcuts.read().await;
        
        if let Some(handler) = shortcuts.get(id) {
            (handler.callback)();
            return true;
        }
        
        false
    }

    pub async fn handle_key_event(&self, key: &str, modifiers: &[KeyModifier]) -> Option<String> {
        let enabled = *self.enabled.read().await;
        if !enabled {
            return None;
        }
        
        let shortcuts = self.shortcuts.read().await;
        
        for (id, handler) in shortcuts.iter() {
            if handler.combo.matches(key, modifiers) {
                (handler.callback)();
                return Some(id.clone());
            }
        }
        
        None
    }

    pub async fn enable(&self) {
        let mut enabled = self.enabled.write().await;
        *enabled = true;
    }

    pub async fn disable(&self) {
        let mut enabled = self.enabled.write().await;
        *enabled = false;
    }

    pub async fn is_enabled(&self) -> bool {
        *self.enabled.read().await
    }

    pub async fn list_shortcuts(&self) -> Vec<(String, String)> {
        let shortcuts = self.shortcuts.read().await;
        shortcuts
            .iter()
            .map(|(id, handler)| (id.clone(), handler.description.clone()))
            .collect()
    }

    pub async fn clear(&self) {
        let mut shortcuts = self.shortcuts.write().await;
        shortcuts.clear();
    }
}

impl Default for ShortcutManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_combo_new() {
        let combo = KeyCombo::new("a");
        assert_eq!(combo.key, "a");
        assert!(combo.modifiers.is_empty());
    }

    #[test]
    fn test_key_combo_with_modifiers() {
        let combo = KeyCombo::new("s")
            .with_ctrl()
            .with_shift();
        
        assert_eq!(combo.key, "s");
        assert_eq!(combo.modifiers.len(), 2);
    }

    #[test]
    fn test_key_combo_matches() {
        let combo = KeyCombo::new("a").with_ctrl();
        
        assert!(combo.matches("a", &[KeyModifier::Ctrl]));
        assert!(!combo.matches("a", &[]));
        assert!(!combo.matches("b", &[KeyModifier::Ctrl]));
    }

    #[test]
    fn test_key_combo_to_string() {
        let combo = KeyCombo::new("s").with_ctrl().with_shift();
        assert_eq!(combo.to_string(), "Ctrl+Shift+s");
    }

    #[tokio::test]
    async fn test_shortcut_manager_new() {
        let manager = ShortcutManager::new();
        assert!(manager.list_shortcuts().await.is_empty());
    }

    #[tokio::test]
    async fn test_shortcut_manager_register() {
        let manager = ShortcutManager::new();
        
        let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let called_clone = called.clone();
        
        manager.register(
            "test-shortcut",
            KeyCombo::new("a").with_ctrl(),
            "Test shortcut",
            move || {
                called_clone.store(true, std::sync::atomic::Ordering::SeqCst);
            },
        ).await;
        
        let shortcuts = manager.list_shortcuts().await;
        assert_eq!(shortcuts.len(), 1);
        assert_eq!(shortcuts[0].0, "test-shortcut");
    }

    #[tokio::test]
    async fn test_shortcut_manager_trigger() {
        let manager = ShortcutManager::new();
        
        let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let called_clone = called.clone();
        
        manager.register(
            "test",
            KeyCombo::new("a"),
            "Test",
            move || {
                called_clone.store(true, std::sync::atomic::Ordering::SeqCst);
            },
        ).await;
        
        manager.trigger("test").await;
        
        assert!(called.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[tokio::test]
    async fn test_shortcut_manager_unregister() {
        let manager = ShortcutManager::new();
        
        manager.register("test", KeyCombo::new("a"), "Test", || {}).await;
        assert_eq!(manager.list_shortcuts().await.len(), 1);
        
        manager.unregister("test").await;
        assert!(manager.list_shortcuts().await.is_empty());
    }

    #[tokio::test]
    async fn test_shortcut_manager_enable_disable() {
        let manager = ShortcutManager::new();
        
        assert!(manager.is_enabled().await);
        
        manager.disable().await;
        assert!(!manager.is_enabled().await);
        
        manager.enable().await;
        assert!(manager.is_enabled().await);
    }

    #[tokio::test]
    async fn test_shortcut_manager_handle_key_event() {
        let manager = ShortcutManager::new();
        
        let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let called_clone = called.clone();
        
        manager.register(
            "Ctrl+a",
            KeyCombo::new("a").with_ctrl(),
            "Test",
            move || {
                called_clone.store(true, std::sync::atomic::Ordering::SeqCst);
            },
        ).await;
        
        let result = manager.handle_key_event("a", &[KeyModifier::Ctrl]).await;
        
        assert!(result.is_some());
        assert!(called.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[tokio::test]
    async fn test_shortcut_manager_disabled_ignores() {
        let manager = ShortcutManager::new();
        
        manager.disable().await;
        
        let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let called_clone = called.clone();
        
        manager.register(
            "Ctrl+a",
            KeyCombo::new("a").with_ctrl(),
            "Test",
            move || {
                called_clone.store(true, std::sync::atomic::Ordering::SeqCst);
            },
        ).await;
        
        let result = manager.handle_key_event("a", &[KeyModifier::Ctrl]).await;
        
        assert!(result.is_none());
        assert!(!called.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[tokio::test]
    async fn test_shortcut_manager_clear() {
        let manager = ShortcutManager::new();
        
        manager.register("a", KeyCombo::new("a"), "Test", || {}).await;
        manager.register("b", KeyCombo::new("b"), "Test", || {}).await;
        
        assert_eq!(manager.list_shortcuts().await.len(), 2);
        
        manager.clear().await;
        
        assert!(manager.list_shortcuts().await.is_empty());
    }
}
