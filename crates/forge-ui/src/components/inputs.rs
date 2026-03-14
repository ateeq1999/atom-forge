//! Forge UI Components - Inputs

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButtonProps {
    pub label: Option<String>,
    pub variant: Option<ButtonVariant>,
    pub size: Option<ButtonSize>,
    pub disabled: Option<bool>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ButtonVariant {
    Default,
    Outline,
    Ghost,
    Destructive,
    Link,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ButtonSize {
    Sm,
    Md,
    Lg,
    Icon,
}

impl Default for ButtonProps {
    fn default() -> Self {
        Self {
            label: None,
            variant: Some(ButtonVariant::Default),
            size: Some(ButtonSize::Md),
            disabled: Some(false),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputProps {
    pub r#type: Option<InputType>,
    pub placeholder: Option<String>,
    pub label: Option<String>,
    pub error: Option<String>,
    pub touched: Option<bool>,
    pub disabled: Option<bool>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InputType {
    Text,
    Email,
    Password,
    Number,
    Search,
    Tel,
    Url,
}

impl Default for InputProps {
    fn default() -> Self {
        Self {
            r#type: Some(InputType::Text),
            placeholder: None,
            label: None,
            error: None,
            touched: Some(false),
            disabled: Some(false),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextareaProps {
    pub placeholder: Option<String>,
    pub label: Option<String>,
    pub error: Option<String>,
    pub auto_resize: Option<bool>,
    pub rows: Option<usize>,
    pub class: Option<String>,
}

impl Default for TextareaProps {
    fn default() -> Self {
        Self {
            placeholder: None,
            label: None,
            error: None,
            auto_resize: Some(true),
            rows: Some(4),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectProps {
    pub options: Vec<SelectOption>,
    pub label: Option<String>,
    pub placeholder: Option<String>,
    pub error: Option<String>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectOption {
    pub label: String,
    pub value: String,
    pub disabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckboxProps {
    pub label: String,
    pub checked: Option<bool>,
    pub indeterminate: Option<bool>,
    pub disabled: Option<bool>,
    pub class: Option<String>,
}

impl Default for CheckboxProps {
    fn default() -> Self {
        Self {
            label: String::new(),
            checked: Some(false),
            indeterminate: Some(false),
            disabled: Some(false),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchProps {
    pub checked: Option<bool>,
    pub disabled: Option<bool>,
    pub class: Option<String>,
}

impl Default for SwitchProps {
    fn default() -> Self {
        Self {
            checked: Some(false),
            disabled: Some(false),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SliderProps {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub value: Option<f64>,
    pub disabled: Option<bool>,
    pub class: Option<String>,
}

impl Default for SliderProps {
    fn default() -> Self {
        Self {
            min: Some(0.0),
            max: Some(100.0),
            step: Some(1.0),
            value: Some(50.0),
            disabled: Some(false),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadioGroupProps {
    pub options: Vec<RadioOption>,
    pub label: Option<String>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadioOption {
    pub label: String,
    pub value: String,
    pub disabled: Option<bool>,
}
