//! Forge UI Component Library

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentProps {
    pub class: Option<String>,
    pub id: Option<String>,
    pub disabled: bool,
}

impl ComponentProps {
    pub fn new() -> Self {
        Self {
            class: None,
            id: None,
            disabled: false,
        }
    }
}

impl Default for ComponentProps {
    fn default() -> Self {
        Self::new()
    }
}

pub struct ComponentRegistry {
    components: Vec<ComponentInfo>,
}

#[derive(Debug, Clone)]
pub struct ComponentInfo {
    pub name: String,
    pub category: ComponentCategory,
    pub props: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ComponentCategory {
    Layout,
    Typography,
    Inputs,
    Feedback,
    Overlays,
    DataDisplay,
    Navigation,
}

impl ComponentRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            components: Vec::new(),
        };
        registry.register_all();
        registry
    }

    fn register_all(&mut self) {
        self.register(
            "button",
            ComponentCategory::Inputs,
            &["variant", "size", "disabled"],
        );
        self.register(
            "input",
            ComponentCategory::Inputs,
            &["type", "placeholder", "disabled", "error"],
        );
        self.register("card", ComponentCategory::Layout, &["class"]);
        self.register("text", ComponentCategory::Typography, &["variant", "size"]);
        self.register("heading", ComponentCategory::Typography, &["level", "size"]);
        self.register(
            "badge",
            ComponentCategory::Typography,
            &["variant", "color"],
        );
        self.register(
            "alert",
            ComponentCategory::Feedback,
            &["variant", "title", "description"],
        );
        self.register("dialog", ComponentCategory::Overlays, &["open", "title"]);
        self.register("tabs", ComponentCategory::Navigation, &["value", "items"]);
    }

    fn register(&mut self, name: &str, category: ComponentCategory, props: &[&str]) {
        self.components.push(ComponentInfo {
            name: name.to_string(),
            category,
            props: props.iter().map(|s| s.to_string()).collect(),
        });
    }

    pub fn list(&self) -> Vec<&ComponentInfo> {
        self.components.iter().collect()
    }

    pub fn list_by_category(&self, category: ComponentCategory) -> Vec<&ComponentInfo> {
        self.components
            .iter()
            .filter(|c| c.category == category)
            .collect()
    }
}

impl Default for ComponentRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButtonProps {
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub disabled: bool,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ButtonVariant {
    Default,
    Outline,
    Ghost,
    Destructive,
    Link,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ButtonSize {
    Sm,
    Md,
    Lg,
    Icon,
}

impl Default for ButtonProps {
    fn default() -> Self {
        Self {
            variant: ButtonVariant::Default,
            size: ButtonSize::Md,
            disabled: false,
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputProps {
    pub input_type: InputType,
    pub placeholder: Option<String>,
    pub disabled: bool,
    pub error: Option<String>,
    pub label: Option<String>,
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InputType {
    Text,
    Email,
    Password,
    Number,
    Search,
    Date,
    Time,
    File,
}

impl Default for InputProps {
    fn default() -> Self {
        Self {
            input_type: InputType::Text,
            placeholder: None,
            disabled: false,
            error: None,
            label: None,
            required: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardProps {
    pub class: Option<String>,
    pub padding: Option<String>,
}

impl Default for CardProps {
    fn default() -> Self {
        Self {
            class: None,
            padding: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextProps {
    pub variant: TextVariant,
    pub size: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TextVariant {
    Body,
    Caption,
    Lead,
    Small,
    Muted,
}

impl Default for TextProps {
    fn default() -> Self {
        Self {
            variant: TextVariant::Body,
            size: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadingProps {
    pub level: HeadingLevel,
    pub size: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
            size: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertProps {
    pub variant: AlertVariant,
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertVariant {
    Info,
    Success,
    Warning,
    Error,
}

impl Default for AlertProps {
    fn default() -> Self {
        Self {
            variant: AlertVariant::Info,
            title: None,
            description: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DialogProps {
    pub open: bool,
    pub title: Option<String>,
    pub description: Option<String>,
}

impl Default for DialogProps {
    fn default() -> Self {
        Self {
            open: false,
            title: None,
            description: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabsProps {
    pub value: Option<String>,
    pub items: Vec<TabItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabItem {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_component_registry() {
        let registry = ComponentRegistry::new();
        assert!(!registry.list().is_empty());
    }

    #[test]
    fn test_list_by_category() {
        let registry = ComponentRegistry::new();
        let inputs = registry.list_by_category(ComponentCategory::Inputs);
        assert!(!inputs.is_empty());
    }

    #[test]
    fn test_button_defaults() {
        let props = ButtonProps::default();
        assert_eq!(props.variant, ButtonVariant::Default);
        assert_eq!(props.size, ButtonSize::Md);
        assert!(!props.disabled);
    }

    #[test]
    fn test_input_defaults() {
        let props = InputProps::default();
        assert_eq!(props.input_type, InputType::Text);
        assert!(!props.disabled);
        assert!(props.error.is_none());
    }

    #[test]
    fn test_alert_defaults() {
        let props = AlertProps::default();
        assert_eq!(props.variant, AlertVariant::Info);
    }

    #[test]
    fn test_dialog_defaults() {
        let props = DialogProps::default();
        assert!(!props.open);
    }
}
