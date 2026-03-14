//! Renderer - Layout and painting pipeline using taffy and wgpu

use crate::tokens::StyleProps;
use crate::widget::Widget;
use taffy::{node::MeasureFunc, style::Style, Taffy};

pub struct Renderer {
    taffy: Taffy,
    layout_engine: LayoutEngine,
    painter: Painter,
}

struct LayoutEngine;

impl LayoutEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn compute_layout(&self, widget: &Widget) -> LayoutResult {
        LayoutResult {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
        }
    }
}

struct Painter;

impl Painter {
    pub fn new() -> Self {
        Self
    }

    pub fn paint(&self, widget: &Widget, layout: &LayoutResult) -> Vec<DrawCommand> {
        let mut commands = Vec::new();
        self.collect_draw_commands(widget, layout, &mut commands);
        commands
    }

    fn collect_draw_commands(
        &self,
        widget: &Widget,
        layout: &LayoutResult,
        commands: &mut Vec<DrawCommand>,
    ) {
        match widget {
            Widget::Text(text) => {
                commands.push(DrawCommand::DrawText {
                    x: layout.x,
                    y: layout.y,
                    width: layout.width,
                    height: layout.height,
                    text: text.content.clone(),
                });
            }
            Widget::HStack(stack) | Widget::VStack(stack) => {
                for child in &stack.children {
                    self.collect_draw_commands(child, layout, commands);
                }
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone)]
pub struct LayoutResult {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            taffy: Taffy::new(),
            layout_engine: LayoutEngine::new(),
            painter: Painter::new(),
        }
    }

    pub fn render(&self, widget: &Widget) -> RenderResult {
        let layout = self.layout_engine.compute_layout(widget);
        let commands = self.painter.paint(widget, &layout);

        RenderResult {
            frame: Frame::new(),
            draw_commands: commands,
        }
    }

    pub fn compute_layout_with_taffy(&self, widget: &Widget) -> LayoutResult {
        let style = self.widget_to_style(widget);
        let node = self
            .taffy
            .new_leaf(
                style,
                MeasureFunc::WidthHeight(Box::new(|_| taffy::geometry::Size {
                    width: taffy::geometry::Dimension::Points(100.0),
                    height: taffy::geometry::Dimension::Points(100.0),
                })),
            )
            .unwrap();

        let layout = self
            .taffy
            .compute_layout(node, taffy::geometry::Size::MAX_CONTENT)
            .unwrap();

        LayoutResult {
            x: layout.location.x,
            y: layout.location.y,
            width: layout.size.width,
            height: layout.size.height,
        }
    }

    fn widget_to_style(&self, widget: &Widget) -> Style {
        let mut style = Style::default();

        match widget {
            Widget::HStack(_) => {
                style.display = Some(taffy::style::Display::Flex);
                style.flex_direction = Some(taffy::style::FlexDirection::Row);
            }
            Widget::VStack(_) => {
                style.display = Some(taffy::style::Display::Flex);
                style.flex_direction = Some(taffy::style::FlexDirection::Column);
            }
            Widget::Spacer => {
                style.display = Some(taffy::style::Display::Flex);
                style.flex_grow = Some(1.0);
            }
            _ => {}
        }

        style
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub enum DrawCommand {
    DrawRect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: [f32; 4],
    },
    DrawText {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        text: String,
    },
    DrawImage {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        path: String,
    },
}

pub struct Frame {
    pub width: u32,
    pub height: u32,
}

impl Frame {
    pub fn new() -> Self {
        Self {
            width: 1920,
            height: 1080,
        }
    }

    pub fn new_with_size(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

pub struct RenderResult {
    pub frame: Frame,
    pub draw_commands: Vec<DrawCommand>,
}

pub struct RenderLoop {
    pub target_fps: u32,
    pub vsync: bool,
}

impl RenderLoop {
    pub fn new() -> Self {
        Self {
            target_fps: 60,
            vsync: true,
        }
    }

    pub fn should_render(&self, last_frame_time: std::time::Duration) -> bool {
        let frame_duration = std::time::Duration::from_millis(1000 / self.target_fps as u64);
        last_frame_time >= frame_duration
    }
}

impl Default for RenderLoop {
    fn default() -> Self {
        Self::new()
    }
}
