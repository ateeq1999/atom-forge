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

// ─────────────────────────────────────────────────────────────────────────────
// Window focus/blur hooks — @on_window_focus / @on_window_blur
// ─────────────────────────────────────────────────────────────────────────────

pub type WindowHookFn = Box<dyn Fn(&str) + Send + Sync>;

pub struct WindowHooks {
    focus_hooks: Vec<WindowHookFn>,
    blur_hooks: Vec<WindowHookFn>,
    close_hooks: Vec<WindowHookFn>,
}

impl WindowHooks {
    pub fn new() -> Self {
        Self {
            focus_hooks: Vec::new(),
            blur_hooks: Vec::new(),
            close_hooks: Vec::new(),
        }
    }

    /// Register `@on_window_focus` handler — called with the focused window ID.
    pub fn on_focus(&mut self, cb: impl Fn(&str) + Send + Sync + 'static) {
        self.focus_hooks.push(Box::new(cb));
    }

    /// Register `@on_window_blur` handler — called with the blurred window ID.
    pub fn on_blur(&mut self, cb: impl Fn(&str) + Send + Sync + 'static) {
        self.blur_hooks.push(Box::new(cb));
    }

    /// Register a close handler — called when a window is closed.
    pub fn on_close(&mut self, cb: impl Fn(&str) + Send + Sync + 'static) {
        self.close_hooks.push(Box::new(cb));
    }

    /// Dispatch a window event to all registered hooks.
    pub fn dispatch(&self, event: &WindowEvent) {
        match event.event_type {
            WindowEventType::Focus => {
                for cb in &self.focus_hooks {
                    cb(&event.window_id);
                }
            }
            WindowEventType::Blur => {
                for cb in &self.blur_hooks {
                    cb(&event.window_id);
                }
            }
            WindowEventType::Close => {
                for cb in &self.close_hooks {
                    cb(&event.window_id);
                }
            }
            _ => {}
        }
    }
}

impl Default for WindowHooks {
    fn default() -> Self {
        Self::new()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// System tray extended — hide_to_tray / show_from_tray
// ─────────────────────────────────────────────────────────────────────────────

pub struct TrayManager {
    tray: SystemTray,
    is_visible: bool,
    hidden_window_ids: Vec<String>,
}

impl TrayManager {
    pub fn new(tray: SystemTray) -> Self {
        Self {
            tray,
            is_visible: true,
            hidden_window_ids: Vec::new(),
        }
    }

    /// Hide all windows to the tray. Records which windows were hidden.
    pub fn hide_to_tray(&mut self, manager: &mut WindowManager) {
        self.hidden_window_ids.clear();
        for info in manager.list_windows() {
            self.hidden_window_ids.push(info.id.clone());
        }
        self.is_visible = false;
        tracing::debug!("Hidden {} window(s) to tray", self.hidden_window_ids.len());
    }

    /// Restore previously hidden windows from the tray.
    pub fn show_from_tray(&mut self, manager: &mut WindowManager) {
        for id in &self.hidden_window_ids {
            manager.focus_window(id);
        }
        self.hidden_window_ids.clear();
        self.is_visible = true;
        tracing::debug!("Restored windows from tray");
    }

    pub fn is_visible(&self) -> bool {
        self.is_visible
    }

    pub fn tray(&self) -> &SystemTray {
        &self.tray
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// forge.open_window / forge.close_window integration helpers
// ─────────────────────────────────────────────────────────────────────────────

/// High-level window controller exposed from `AtomForge`.
/// Wraps `WindowManager` + `WindowHooks` + optional `TrayManager`.
pub struct WindowController {
    manager: WindowManager,
    hooks: WindowHooks,
    tray: Option<TrayManager>,
}

impl WindowController {
    pub fn new() -> Self {
        Self {
            manager: WindowManager::new(),
            hooks: WindowHooks::new(),
            tray: None,
        }
    }

    pub fn with_tray(mut self, tray: SystemTray) -> Self {
        self.tray = Some(TrayManager::new(tray));
        self
    }

    /// Open a new window and dispatch focus hooks for it.
    pub fn open_window(&mut self, config: WindowConfig) -> String {
        let id = self.manager.open_window(config);
        self.hooks.dispatch(&WindowEvent {
            window_id: id.clone(),
            event_type: WindowEventType::Focus,
        });
        id
    }

    /// Close a window and dispatch close + blur hooks for it.
    pub fn close_window(&mut self, id: &str) -> bool {
        self.hooks.dispatch(&WindowEvent {
            window_id: id.to_string(),
            event_type: WindowEventType::Blur,
        });
        self.hooks.dispatch(&WindowEvent {
            window_id: id.to_string(),
            event_type: WindowEventType::Close,
        });
        self.manager.close_window(id)
    }

    /// Register `@on_window_focus` callback.
    pub fn on_window_focus(&mut self, cb: impl Fn(&str) + Send + Sync + 'static) {
        self.hooks.on_focus(cb);
    }

    /// Register `@on_window_blur` callback.
    pub fn on_window_blur(&mut self, cb: impl Fn(&str) + Send + Sync + 'static) {
        self.hooks.on_blur(cb);
    }

    /// Hide all windows to the system tray.
    pub fn hide_to_tray(&mut self) {
        if let Some(ref mut tray) = self.tray {
            tray.hide_to_tray(&mut self.manager);
        }
    }

    /// Restore windows from the system tray.
    pub fn show_from_tray(&mut self) {
        if let Some(ref mut tray) = self.tray {
            tray.show_from_tray(&mut self.manager);
        }
    }

    pub fn manager(&self) -> &WindowManager {
        &self.manager
    }

    pub fn manager_mut(&mut self) -> &mut WindowManager {
        &mut self.manager
    }
}

impl Default for WindowController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod window_controller_tests {
    use super::*;

    #[test]
    fn test_open_and_close_window() {
        let mut ctrl = WindowController::new();
        let id = ctrl.open_window(WindowConfig::new().title("Test"));
        assert!(ctrl.manager().get_window(&id).is_some());

        let closed = ctrl.close_window(&id);
        assert!(closed);
        assert!(ctrl.manager().get_window(&id).is_none());
    }

    #[test]
    fn test_focus_blur_hooks_on_open_close() {
        use std::sync::{Arc, Mutex};

        let log: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

        let mut ctrl = WindowController::new();

        let log_focus = log.clone();
        ctrl.on_window_focus(move |id| log_focus.lock().unwrap().push(format!("focus:{id}")));

        let log_blur = log.clone();
        ctrl.on_window_blur(move |id| log_blur.lock().unwrap().push(format!("blur:{id}")));

        let id = ctrl.open_window(WindowConfig::new());
        ctrl.close_window(&id);

        let events = log.lock().unwrap();
        assert!(events.iter().any(|e| e.starts_with("focus:")));
        assert!(events.iter().any(|e| e.starts_with("blur:")));
    }

    #[test]
    fn test_hide_show_tray() {
        let tray = SystemTray::new().tooltip("Test App");
        let mut ctrl = WindowController::new().with_tray(tray);

        ctrl.open_window(WindowConfig::new().title("Main"));
        ctrl.hide_to_tray();

        assert!(!ctrl.tray.as_ref().unwrap().is_visible());

        ctrl.show_from_tray();
        assert!(ctrl.tray.as_ref().unwrap().is_visible());
    }
}

pub mod exports {
    pub use super::{
        SystemTray, TrayManager, TrayMenuItem, WindowConfig, WindowController, WindowEvent,
        WindowEventType, WindowHooks, WindowInfo, WindowManager,
    };
}
