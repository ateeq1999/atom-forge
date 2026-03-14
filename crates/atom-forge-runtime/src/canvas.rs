//! Canvas - Custom drawing support

use serde::{Deserialize, Serialize};

pub struct Canvas {
    pub width: f32,
    pub height: f32,
    pub painter_name: String,
}

impl Canvas {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            painter_name: String::new(),
        }
    }

    pub fn painter(mut self, name: &str) -> Self {
        self.painter_name = name.to_string();
        self
    }
}

pub trait Painter: Send + Sync {
    fn paint(&self, ctx: &mut PaintContext, data: &serde_json::Value);
}

pub struct PaintContext {
    width: f32,
    height: f32,
    commands: Vec<PaintCommand>,
}

impl PaintContext {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            commands: Vec::new(),
        }
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        self.commands.push(PaintCommand::FillRect {
            x,
            y,
            width,
            height,
            color,
        });
    }

    pub fn stroke_rect(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: Color,
        stroke_width: f32,
    ) {
        self.commands.push(PaintCommand::StrokeRect {
            x,
            y,
            width,
            height,
            color,
            stroke_width,
        });
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, radius: f32, color: Color) {
        self.commands.push(PaintCommand::FillCircle {
            cx,
            cy,
            radius,
            color,
        });
    }

    pub fn stroke_circle(
        &mut self,
        cx: f32,
        cy: f32,
        radius: f32,
        color: Color,
        stroke_width: f32,
    ) {
        self.commands.push(PaintCommand::StrokeCircle {
            cx,
            cy,
            radius,
            color,
            stroke_width,
        });
    }

    pub fn draw_line(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: Color,
        stroke_width: f32,
    ) {
        self.commands.push(PaintCommand::Line {
            x1,
            y1,
            x2,
            y2,
            color,
            stroke_width,
        });
    }

    pub fn draw_path(&mut self, path: &[Point], color: Color, stroke_width: f32) {
        self.commands.push(PaintCommand::Path {
            points: path.to_vec(),
            color,
            stroke_width,
        });
    }

    pub fn draw_text(
        &mut self,
        x: f32,
        y: f32,
        text: &str,
        font: &str,
        font_size: f32,
        color: Color,
    ) {
        self.commands.push(PaintCommand::Text {
            x,
            y,
            text: text.to_string(),
            font: font.to_string(),
            font_size,
            color,
        });
    }

    pub fn draw_image(&mut self, x: f32, y: f32, width: f32, height: f32, path: &str) {
        self.commands.push(PaintCommand::Image {
            x,
            y,
            width,
            height,
            path: path.to_string(),
        });
    }

    pub fn into_commands(self) -> Vec<PaintCommand> {
        self.commands
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: 1.0,
        }
    }

    pub fn rgba(r: u8, g: u8, b: u8, a: f32) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a,
        }
    }

    pub fn transparent() -> Self {
        Self {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub enum PaintCommand {
    FillRect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: Color,
    },
    StrokeRect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: Color,
        stroke_width: f32,
    },
    FillCircle {
        cx: f32,
        cy: f32,
        radius: f32,
        color: Color,
    },
    StrokeCircle {
        cx: f32,
        cy: f32,
        radius: f32,
        color: Color,
        stroke_width: f32,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: Color,
        stroke_width: f32,
    },
    Path {
        points: Vec<Point>,
        color: Color,
        stroke_width: f32,
    },
    Text {
        x: f32,
        y: f32,
        text: String,
        font: String,
        font_size: f32,
        color: Color,
    },
    Image {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        path: String,
    },
}

pub struct CanvasManager {
    painters: std::collections::HashMap<String, Box<dyn Painter>>,
}

impl CanvasManager {
    pub fn new() -> Self {
        Self {
            painters: std::collections::HashMap::new(),
        }
    }

    pub fn register_painter<P: Painter + 'static>(&mut self, name: &str, painter: P) {
        self.painters.insert(name.to_string(), Box::new(painter));
    }

    pub fn paint(&self, name: &str, ctx: &mut PaintContext, data: &serde_json::Value) -> bool {
        if let Some(painter) = self.painters.get(name) {
            painter.paint(ctx, data);
            true
        } else {
            false
        }
    }

    pub fn has_painter(&self, name: &str) -> bool {
        self.painters.contains_key(name)
    }
}

impl Default for CanvasManager {
    fn default() -> Self {
        Self::new()
    }
}
