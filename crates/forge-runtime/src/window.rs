//! Multi-Window and System Tray Support

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub resizable: bool,
    pub decorations: bool,
    pub transparent: bool,
    pub always_on_top: bool,
    pub screen: Option<usize>,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "Atom Forge".to_string(),
            width: 800,
            height: 600,
            x: None,
            y: None,
            resizable: true,
            decorations: true,
            transparent: false,
            always_on_top: false,
            screen: None,
        }
    }
}

impl WindowConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn position(mut self, x: i32, y: i32) -> Self {
        self.x = Some(x);
        self.y = Some(y);
        self
    }

    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub fn decorations(mut self, decorations: bool) -> Self {
        self.decorations = decorations;
        self
    }

    pub fn transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }

    pub fn always_on_top(mut self, always_on_top: bool) -> Self {
        self.always_on_top = always_on_top;
        self
    }
}

pub struct WindowManager {
    windows: HashMap<String, WindowInfo>,
    active_window: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub id: String,
    pub config: WindowConfig,
    pub screen: String,
    pub is_focused: bool,
}

impl WindowManager {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
            active_window: None,
        }
    }

    pub fn open_window(&mut self, config: WindowConfig) -> String {
        let id = uuid::Uuid::new_v4().to_string();

        let info = WindowInfo {
            id: id.clone(),
            config,
            screen: "main".to_string(),
            is_focused: true,
        };

        self.windows.insert(id.clone(), info);
        self.active_window = Some(id.clone());

        id
    }

    pub fn close_window(&mut self, id: &str) -> bool {
        self.windows.remove(id).is_some()
    }

    pub fn focus_window(&mut self, id: &str) -> bool {
        if self.windows.contains_key(id) {
            for (_, info) in &mut self.windows {
                info.is_focused = info.id == id;
            }
            self.active_window = Some(id.to_string());
            true
        } else {
            false
        }
    }

    pub fn get_window(&self, id: &str) -> Option<&WindowInfo> {
        self.windows.get(id)
    }

    pub fn list_windows(&self) -> Vec<&WindowInfo> {
        self.windows.values().collect()
    }

    pub fn active_window_id(&self) -> Option<&str> {
        self.active_window.as_deref()
    }
}

impl Default for WindowManager {
    fn default() -> Self {
        Self::new()
    }
}

pub struct SystemTray {
    icon_path: Option<String>,
    tooltip: Option<String>,
    menu: Vec<TrayMenuItem>,
    click_handler: Option<Box<dyn Fn() + Send + Sync>>,
}

#[derive(Debug, Clone)]
pub struct TrayMenuItem {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub divider: bool,
}

impl SystemTray {
    pub fn new() -> Self {
        Self {
            icon_path: None,
            tooltip: None,
            menu: Vec::new(),
            click_handler: None,
        }
    }

    pub fn icon(mut self, path: &str) -> Self {
        self.icon_path = Some(path.to_string());
        self
    }

    pub fn tooltip(mut self, tooltip: &str) -> Self {
        self.tooltip = Some(tooltip.to_string());
        self
    }

    pub fn menu_item(mut self, id: &str, label: &str) -> Self {
        self.menu.push(TrayMenuItem {
            id: id.to_string(),
            label: label.to_string(),
            enabled: true,
            divider: false,
        });
        self
    }

    pub fn divider(mut self) -> Self {
        self.menu.push(TrayMenuItem {
            id: uuid::Uuid::new_v4().to_string(),
            label: String::new(),
            enabled: false,
            divider: true,
        });
        self
    }

    pub fn on_click(mut self, handler: impl Fn() + Send + Sync + 'static) -> Self {
        self.click_handler = Some(Box::new(handler));
        self
    }
}

impl Default for SystemTray {
    fn default() -> Self {
        Self::new()
    }
}

pub struct WindowEvent {
    pub window_id: String,
    pub event_type: WindowEventType,
}

#[derive(Debug, Clone)]
pub enum WindowEventType {
    Focus,
    Blur,
    Close,
    Minimize,
    Maximize,
    Restore,
    Resize { width: u32, height: u32 },
    Move { x: i32, y: i32 },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_config_default() {
        let config = WindowConfig::default();
        assert_eq!(config.title, "Atom Forge");
        assert_eq!(config.width, 800);
        assert_eq!(config.height, 600);
        assert!(config.resizable);
        assert!(config.decorations);
    }

    #[test]
    fn test_window_config_builder() {
        let config = WindowConfig::new()
            .title("My App")
            .size(1024, 768)
            .position(100, 200)
            .resizable(false)
            .always_on_top(true);

        assert_eq!(config.title, "My App");
        assert_eq!(config.width, 1024);
        assert_eq!(config.height, 768);
        assert_eq!(config.x, Some(100));
        assert_eq!(config.y, Some(200));
        assert!(!config.resizable);
        assert!(config.always_on_top);
    }

    #[test]
    fn test_window_manager_creation() {
        let manager = WindowManager::new();
        assert!(manager.windows.is_empty());
    }

    #[test]
    fn test_window_manager_open_window() {
        let mut manager = WindowManager::new();

        let config = WindowConfig::new().title("Test");
        let id = manager.open_window(config);

        assert!(!id.is_empty());
        assert!(manager.windows.contains_key(&id));
    }

    #[test]
    fn test_window_manager_close_window() {
        let mut manager = WindowManager::new();

        let config = WindowConfig::new();
        let id = manager.open_window(config);

        let closed = manager.close_window(&id);
        assert!(closed);
        assert!(!manager.windows.contains_key(&id));
    }

    #[test]
    fn test_window_manager_focus_window() {
        let mut manager = WindowManager::new();

        let id1 = manager.open_window(WindowConfig::new().title("Window1"));
        let id2 = manager.open_window(WindowConfig::new().title("Window2"));

        manager.focus_window(&id1);

        let win1 = manager.get_window(&id1).unwrap();
        let win2 = manager.get_window(&id2).unwrap();

        assert!(win1.is_focused);
        assert!(!win2.is_focused);
    }

    #[test]
    fn test_window_manager_list_windows() {
        let mut manager = WindowManager::new();

        manager.open_window(WindowConfig::new().title("Window1"));
        manager.open_window(WindowConfig::new().title("Window2"));

        let windows = manager.list_windows();
        assert_eq!(windows.len(), 2);
    }

    #[test]
    fn test_system_tray_builder() {
        let tray = SystemTray::new()
            .icon("/path/to/icon.png")
            .tooltip("My App")
            .menu_item("show", "Show Window")
            .menu_item("quit", "Quit")
            .divider();

        assert_eq!(tray.icon_path, Some("/path/to/icon.png".to_string()));
        assert_eq!(tray.tooltip, Some("My App".to_string()));
        assert_eq!(tray.menu.len(), 3);
    }

    #[test]
    fn test_system_tray_menu_items() {
        let tray = SystemTray::new()
            .menu_item("item1", "Item 1")
            .menu_item("item2", "Item 2");

        assert_eq!(tray.menu[0].label, "Item 1");
        assert_eq!(tray.menu[1].label, "Item 2");
    }

    #[test]
    fn test_window_event_types() {
        let focus = WindowEventType::Focus;
        let blur = WindowEventType::Blur;
        let close = WindowEventType::Close;
        let resize = WindowEventType::Resize {
            width: 800,
            height: 600,
        };
        let _move = WindowEventType::Move { x: 100, y: 200 };

        assert!(matches!(focus, WindowEventType::Focus));
        assert!(matches!(blur, WindowEventType::Blur));
        assert!(matches!(close, WindowEventType::Close));
        assert!(matches!(
            resize,
            WindowEventType::Resize {
                width: 800,
                height: 600
            }
        ));
    }
}

pub mod exports {
    pub use super::{
        SystemTray, TrayMenuItem, WindowConfig, WindowEvent, WindowEventType, WindowInfo,
        WindowManager,
    };
}
