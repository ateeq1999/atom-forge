//! Forge UI Components - Layout

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutProps {
    pub header: Option<bool>,
    pub sidebar: Option<bool>,
    pub content: Option<bool>,
    pub class: Option<String>,
}

impl Default for LayoutProps {
    fn default() -> Self {
        Self {
            header: Some(true),
            sidebar: Some(true),
            content: Some(true),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardProps {
    pub class: Option<String>,
    pub variant: Option<CardVariant>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CardVariant {
    Default,
    Outlined,
    Filled,
}

impl Default for CardProps {
    fn default() -> Self {
        Self {
            class: None,
            variant: Some(CardVariant::Default),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeparatorProps {
    pub orientation: Orientation,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

impl Default for SeparatorProps {
    fn default() -> Self {
        Self {
            orientation: Orientation::Horizontal,
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrollAreaProps {
    pub class: Option<String>,
    pub scrollbar: Option<bool>,
}

impl Default for ScrollAreaProps {
    fn default() -> Self {
        Self {
            class: None,
            scrollbar: Some(true),
        }
    }
}
