//! Forge UI Components - Overlays

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DialogProps {
    pub open: Option<bool>,
    pub on_open_change: Option<String>,
    pub class: Option<String>,
}

impl Default for DialogProps {
    fn default() -> Self {
        Self {
            open: Some(false),
            on_open_change: None,
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetProps {
    pub open: Option<bool>,
    pub side: Option<SheetSide>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SheetSide {
    Top,
    Right,
    Bottom,
    Left,
}

impl Default for SheetProps {
    fn default() -> Self {
        Self {
            open: Some(false),
            side: Some(SheetSide::Right),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopoverProps {
    pub open: Option<bool>,
    pub class: Option<String>,
}

impl Default for PopoverProps {
    fn default() -> Self {
        Self {
            open: Some(false),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextMenuProps {
    pub items: Vec<MenuItem>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuItem {
    pub label: String,
    pub shortcut: Option<String>,
    pub disabled: Option<bool>,
    pub divider: Option<bool>,
    pub children: Option<Vec<MenuItem>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropdownMenuProps {
    pub trigger: Option<String>,
    pub items: Vec<MenuItem>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandProps {
    pub placeholder: Option<String>,
    pub class: Option<String>,
}

impl Default for CommandProps {
    fn default() -> Self {
        Self {
            placeholder: Some("Type a command...".to_string()),
            class: None,
        }
    }
}
