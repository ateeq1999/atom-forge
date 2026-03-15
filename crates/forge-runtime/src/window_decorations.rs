//! Custom window decorations (frameless windows)

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq)]
pub enum WindowDecorationsMode {
    Default,
    Frameless,
    Transparent,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TitleBarStyle {
    Normal,
    Hidden,
    Compact,
    Transparent,
}

#[derive(Debug, Clone)]
pub struct CustomWindowOptions {
    pub decorations: WindowDecorationsMode,
    pub title_bar_style: TitleBarStyle,
    pub title_bar_height: u32,
    pub drag_region_enabled: bool,
    pub custom_title_bar: bool,
    pub border_radius: u32,
    pub shadow: bool,
    pub always_on_top: bool,
    pub fullscreen: bool,
}

impl Default for CustomWindowOptions {
    fn default() -> Self {
        Self {
            decorations: WindowDecorationsMode::Default,
            title_bar_style: TitleBarStyle::Normal,
            title_bar_height: 32,
            drag_region_enabled: true,
            custom_title_bar: false,
            border_radius: 0,
            shadow: true,
            always_on_top: false,
            fullscreen: false,
        }
    }
}

impl CustomWindowOptions {
    pub fn frameless() -> Self {
        Self {
            decorations: WindowDecorationsMode::Frameless,
            title_bar_style: TitleBarStyle::Hidden,
            drag_region_enabled: false,
            custom_title_bar: true,
            ..Default::default()
        }
    }

    pub fn transparent() -> Self {
        Self {
            decorations: WindowDecorationsMode::Transparent,
            title_bar_style: TitleBarStyle::Transparent,
            drag_region_enabled: true,
            custom_title_bar: true,
            shadow: false,
            ..Default::default()
        }
    }

    pub fn with_title_bar_style(mut self, style: TitleBarStyle) -> Self {
        self.title_bar_style = style;
        self
    }

    pub fn with_title_bar_height(mut self, height: u32) -> Self {
        self.title_bar_height = height;
        self
    }

    pub fn with_drag_region(mut self, enabled: bool) -> Self {
        self.drag_region_enabled = enabled;
        self
    }

    pub fn with_border_radius(mut self, radius: u32) -> Self {
        self.border_radius = radius;
        self
    }

    pub fn with_shadow(mut self, enabled: bool) -> Self {
        self.shadow = enabled;
        self
    }

    pub fn always_on_top(mut self) -> Self {
        self.always_on_top = true;
        self
    }
}

#[derive(Clone)]
pub struct CustomWindowManager {
    windows: Arc<RwLock<HashMap<String, CustomWindowOptions>>>,
    active_window: Arc<RwLock<Option<String>>>,
}

impl CustomWindowManager {
    pub fn new() -> Self {
        Self {
            windows: Arc::new(RwLock::new(HashMap::new())),
            active_window: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn register_window(&self, id: impl Into<String>, options: CustomWindowOptions) {
        let mut windows = self.windows.write().await;
        windows.insert(id.into(), options);
    }

    pub async fn get_window(&self, id: &str) -> Option<CustomWindowOptions> {
        let windows = self.windows.read().await;
        windows.get(id).cloned()
    }

    pub async fn update_window(&self, id: &str, options: CustomWindowOptions) -> bool {
        let mut windows = self.windows.write().await;
        if windows.contains_key(id) {
            windows.insert(id.to_string(), options);
            true
        } else {
            false
        }
    }

    pub async fn remove_window(&self, id: &str) {
        let mut windows = self.windows.write().await;
        windows.remove(id);
    }

    pub async fn list_windows(&self) -> Vec<String> {
        let windows = self.windows.read().await;
        windows.keys().cloned().collect()
    }

    pub async fn set_active_window(&self, id: &str) -> bool {
        let windows = self.windows.read().await;
        if windows.contains_key(id) {
            let mut active = self.active_window.write().await;
            *active = Some(id.to_string());
            true
        } else {
            false
        }
    }

    pub async fn get_active_window(&self) -> Option<CustomWindowOptions> {
        let active = self.active_window.read().await;
        if let Some(id) = active.as_ref() {
            let windows = self.windows.read().await;
            windows.get(id).cloned()
        } else {
            None
        }
    }

    pub async fn clear_active_window(&self) {
        let mut active = self.active_window.write().await;
        *active = None;
    }
}

impl Default for CustomWindowManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_custom_window_options_default() {
        let options = CustomWindowOptions::default();
        assert_eq!(options.decorations, WindowDecorationsMode::Default);
        assert_eq!(options.title_bar_style, TitleBarStyle::Normal);
        assert_eq!(options.title_bar_height, 32);
    }

    #[test]
    fn test_custom_window_options_frameless() {
        let options = CustomWindowOptions::frameless();
        assert_eq!(options.decorations, WindowDecorationsMode::Frameless);
        assert_eq!(options.title_bar_style, TitleBarStyle::Hidden);
        assert!(options.custom_title_bar);
    }

    #[test]
    fn test_custom_window_options_transparent() {
        let options = CustomWindowOptions::transparent();
        assert_eq!(options.decorations, WindowDecorationsMode::Transparent);
        assert_eq!(options.title_bar_style, TitleBarStyle::Transparent);
    }

    #[test]
    fn test_custom_window_options_with_title_bar_style() {
        let options = CustomWindowOptions::default()
            .with_title_bar_style(TitleBarStyle::Compact);
        assert_eq!(options.title_bar_style, TitleBarStyle::Compact);
    }

    #[test]
    fn test_custom_window_options_with_title_bar_height() {
        let options = CustomWindowOptions::default()
            .with_title_bar_height(48);
        assert_eq!(options.title_bar_height, 48);
    }

    #[test]
    fn test_custom_window_options_with_drag_region() {
        let options = CustomWindowOptions::default()
            .with_drag_region(false);
        assert!(!options.drag_region_enabled);
    }

    #[test]
    fn test_custom_window_options_with_border_radius() {
        let options = CustomWindowOptions::default()
            .with_border_radius(8);
        assert_eq!(options.border_radius, 8);
    }

    #[test]
    fn test_custom_window_options_with_shadow() {
        let options = CustomWindowOptions::default()
            .with_shadow(false);
        assert!(!options.shadow);
    }

    #[test]
    fn test_custom_window_options_always_on_top() {
        let options = CustomWindowOptions::default()
            .always_on_top();
        assert!(options.always_on_top);
    }

    #[tokio::test]
    async fn test_custom_window_manager_new() {
        let manager = CustomWindowManager::new();
        assert!(manager.list_windows().await.is_empty());
    }

    #[tokio::test]
    async fn test_custom_window_manager_register_window() {
        let manager = CustomWindowManager::new();
        
        manager.register_window(
            "main-window",
            CustomWindowOptions::frameless()
        ).await;
        
        let windows = manager.list_windows().await;
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0], "main-window");
    }

    #[tokio::test]
    async fn test_custom_window_manager_get_window() {
        let manager = CustomWindowManager::new();
        
        manager.register_window(
            "main-window",
            CustomWindowOptions::frameless()
        ).await;
        
        let window = manager.get_window("main-window").await;
        assert!(window.is_some());
        
        let not_found = manager.get_window("nonexistent").await;
        assert!(not_found.is_none());
    }

    #[tokio::test]
    async fn test_custom_window_manager_update_window() {
        let manager = CustomWindowManager::new();
        
        manager.register_window("main-window", CustomWindowOptions::default()).await;
        
        let updated = manager.update_window(
            "main-window",
            CustomWindowOptions::frameless()
        ).await;
        
        assert!(updated);
        
        let window = manager.get_window("main-window").await;
        assert!(window.unwrap().custom_title_bar);
    }

    #[tokio::test]
    async fn test_custom_window_manager_update_nonexistent() {
        let manager = CustomWindowManager::new();
        
        let updated = manager.update_window(
            "nonexistent",
            CustomWindowOptions::default()
        ).await;
        
        assert!(!updated);
    }

    #[tokio::test]
    async fn test_custom_window_manager_remove_window() {
        let manager = CustomWindowManager::new();
        
        manager.register_window("main-window", CustomWindowOptions::default()).await;
        assert_eq!(manager.list_windows().await.len(), 1);
        
        manager.remove_window("main-window").await;
        assert!(manager.list_windows().await.is_empty());
    }

    #[tokio::test]
    async fn test_custom_window_manager_set_active_window() {
        let manager = CustomWindowManager::new();
        
        manager.register_window("main-window", CustomWindowOptions::default()).await;
        
        let result = manager.set_active_window("main-window").await;
        assert!(result);
        
        let active = manager.get_active_window().await;
        assert!(active.is_some());
    }

    #[tokio::test]
    async fn test_custom_window_manager_clear_active_window() {
        let manager = CustomWindowManager::new();
        
        manager.register_window("main-window", CustomWindowOptions::default()).await;
        manager.set_active_window("main-window").await;
        
        manager.clear_active_window().await;
        
        let active = manager.get_active_window().await;
        assert!(active.is_none());
    }
}
