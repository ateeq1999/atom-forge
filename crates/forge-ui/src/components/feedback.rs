//! Forge UI Components - Feedback

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertProps {
    pub variant: Option<AlertVariant>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertVariant {
    Info,
    Success,
    Warning,
    Destructive,
}

impl Default for AlertProps {
    fn default() -> Self {
        Self {
            variant: Some(AlertVariant::Info),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToastProps {
    pub title: Option<String>,
    pub description: Option<String>,
    pub variant: Option<ToastVariant>,
    pub duration: Option<u64>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToastVariant {
    Default,
    Success,
    Warning,
    Error,
}

impl Default for ToastProps {
    fn default() -> Self {
        Self {
            title: None,
            description: None,
            variant: Some(ToastVariant::Default),
            duration: Some(5000),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressProps {
    pub value: Option<f32>,
    pub indeterminate: Option<bool>,
    pub class: Option<String>,
}

impl Default for ProgressProps {
    fn default() -> Self {
        Self {
            value: Some(0.0),
            indeterminate: Some(false),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpinnerProps {
    pub size: Option<SpinnerSize>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SpinnerSize {
    Sm,
    Md,
    Lg,
}

impl Default for SpinnerProps {
    fn default() -> Self {
        Self {
            size: Some(SpinnerSize::Md),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkeletonProps {
    pub width: Option<String>,
    pub height: Option<String>,
    pub variant: Option<SkeletonVariant>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SkeletonVariant {
    Text,
    Circular,
    Rectangular,
}

impl Default for SkeletonProps {
    fn default() -> Self {
        Self {
            width: Some("100%".to_string()),
            height: Some("1rem".to_string()),
            variant: Some(SkeletonVariant::Rectangular),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TooltipProps {
    pub content: String,
    pub side: Option<TooltipSide>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TooltipSide {
    Top,
    Right,
    Bottom,
    Left,
}

impl Default for TooltipProps {
    fn default() -> Self {
        Self {
            content: String::new(),
            side: Some(TooltipSide::Top),
            class: None,
        }
    }
}
