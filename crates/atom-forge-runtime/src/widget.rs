//! Widget types and widget tree

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Widget {
    Text(TextWidget),
    HStack(HStackWidget),
    VStack(VStackWidget),
    ZStack(ZStackWidget),
    Spacer,
    Button(ButtonWidget),
    Image(ImageWidget),
    Canvas(CanvasWidget),
    Component(ComponentWidget),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextWidget {
    pub content: String,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HStackWidget {
    pub children: Vec<Widget>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VStackWidget {
    pub children: Vec<Widget>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZStackWidget {
    pub children: Vec<Widget>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpacerWidget {
    pub length: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButtonWidget {
    pub label: String,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub on_press: Option<String>,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageWidget {
    pub src: String,
    pub alt: Option<String>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasWidget {
    pub width: f32,
    pub height: f32,
    pub painter: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentWidget {
    pub name: String,
    pub props: serde_json::Value,
}

impl Widget {
    pub fn text(content: impl Into<String>) -> Self {
        Widget::Text(TextWidget {
            content: content.into(),
            class: None,
        })
    }

    pub fn vstack(children: Vec<Widget>) -> Self {
        Widget::VStack(VStackWidget {
            children,
            class: None,
        })
    }

    pub fn hstack(children: Vec<Widget>) -> Self {
        Widget::HStack(HStackWidget {
            children,
            class: None,
        })
    }

    pub fn spacer() -> Self {
        Widget::Spacer
    }

    pub fn button(label: impl Into<String>) -> Self {
        Widget::Button(ButtonWidget {
            label: label.into(),
            variant: ButtonVariant::Default,
            size: ButtonSize::Md,
            on_press: None,
            class: None,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetTree {
    pub root: Widget,
    pub metadata: WidgetMetadata,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WidgetMetadata {
    pub dirty_regions: Vec<DirtyRegion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirtyRegion {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl WidgetTree {
    pub fn new(root: Widget) -> Self {
        Self {
            root,
            metadata: WidgetMetadata::default(),
        }
    }
}
