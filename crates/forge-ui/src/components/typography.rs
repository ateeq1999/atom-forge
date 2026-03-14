//! Forge UI Components - Typography

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadingProps {
    pub level: HeadingLevel,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HeadingLevel {
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
}

impl Default for HeadingProps {
    fn default() -> Self {
        Self {
            level: HeadingLevel::H1,
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextProps {
    pub variant: Option<TextVariant>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TextVariant {
    Default,
    Muted,
    Lead,
    Small,
    Caption,
    Link,
}

impl Default for TextProps {
    fn default() -> Self {
        Self {
            variant: Some(TextVariant::Default),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BadgeProps {
    pub label: String,
    pub variant: Option<BadgeVariant>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BadgeVariant {
    Default,
    Secondary,
    Success,
    Warning,
    Destructive,
}

impl Default for BadgeProps {
    fn default() -> Self {
        Self {
            label: String::new(),
            variant: Some(BadgeVariant::Default),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeProps {
    pub code: String,
    pub inline: Option<bool>,
    pub class: Option<String>,
}

impl Default for CodeProps {
    fn default() -> Self {
        Self {
            code: String::new(),
            inline: Some(true),
            class: None,
        }
    }
}
