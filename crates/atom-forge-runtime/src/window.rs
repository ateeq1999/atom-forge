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

pub mod exports {
    pub use super::{
        SystemTray, TrayMenuItem, WindowConfig, WindowEvent, WindowEventType, WindowInfo,
        WindowManager,
    };
}
