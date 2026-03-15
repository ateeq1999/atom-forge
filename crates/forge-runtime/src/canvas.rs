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

    pub fn width(&self) -> f32 {
        self.width
    }

    pub fn height(&self) -> f32 {
        self.height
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canvas_new() {
        let canvas = Canvas::new(100.0, 200.0);
        assert_eq!(canvas.width, 100.0);
        assert_eq!(canvas.height, 200.0);
        assert!(canvas.painter_name.is_empty());
    }

    #[test]
    fn test_canvas_builder() {
        let canvas = Canvas::new(100.0, 100.0).painter("my-painter");
        assert_eq!(canvas.painter_name, "my-painter");
    }

    #[test]
    fn test_paint_context_new() {
        let ctx = PaintContext::new(800.0, 600.0);
        assert_eq!(ctx.width, 800.0);
        assert_eq!(ctx.height, 600.0);
        assert!(ctx.commands.is_empty());
    }

    #[test]
    fn test_paint_context_fill_rect() {
        let mut ctx = PaintContext::new(800.0, 600.0);
        ctx.fill_rect(0.0, 0.0, 100.0, 50.0, Color::rgb(255, 0, 0));

        let commands = ctx.into_commands();
        assert_eq!(commands.len(), 1);

        if let PaintCommand::FillRect {
            x,
            y,
            width,
            height,
            color,
        } = &commands[0]
        {
            assert_eq!(*x, 0.0);
            assert_eq!(*y, 0.0);
            assert_eq!(*width, 100.0);
            assert_eq!(*height, 50.0);
            assert_eq!(color.r, 1.0);
        } else {
            panic!("Expected FillRect command");
        }
    }

    #[test]
    fn test_paint_context_stroke_rect() {
        let mut ctx = PaintContext::new(800.0, 600.0);
        ctx.stroke_rect(10.0, 10.0, 80.0, 40.0, Color::rgb(0, 0, 255), 2.0);

        let commands = ctx.into_commands();
        assert_eq!(commands.len(), 1);

        if let PaintCommand::StrokeRect { stroke_width, .. } = &commands[0] {
            assert_eq!(*stroke_width, 2.0);
        } else {
            panic!("Expected StrokeRect command");
        }
    }

    #[test]
    fn test_paint_context_fill_circle() {
        let mut ctx = PaintContext::new(800.0, 600.0);
        ctx.fill_circle(100.0, 100.0, 50.0, Color::rgb(0, 255, 0));

        let commands = ctx.into_commands();
        assert_eq!(commands.len(), 1);

        if let PaintCommand::FillCircle { cx, cy, radius, .. } = &commands[0] {
            assert_eq!(*cx, 100.0);
            assert_eq!(*cy, 100.0);
            assert_eq!(*radius, 50.0);
        } else {
            panic!("Expected FillCircle command");
        }
    }

    #[test]
    fn test_paint_context_stroke_circle() {
        let mut ctx = PaintContext::new(800.0, 600.0);
        ctx.stroke_circle(50.0, 50.0, 25.0, Color::rgb(128, 128, 128), 1.5);

        let commands = ctx.into_commands();
        assert_eq!(commands.len(), 1);
    }

    #[test]
    fn test_paint_context_draw_line() {
        let mut ctx = PaintContext::new(800.0, 600.0);
        ctx.draw_line(0.0, 0.0, 100.0, 100.0, Color::rgb(0, 0, 0), 1.0);

        let commands = ctx.into_commands();
        assert_eq!(commands.len(), 1);

        if let PaintCommand::Line { x1, y1, x2, y2, .. } = &commands[0] {
            assert_eq!(*x1, 0.0);
            assert_eq!(*y1, 0.0);
            assert_eq!(*x2, 100.0);
            assert_eq!(*y2, 100.0);
        } else {
            panic!("Expected Line command");
        }
    }

    #[test]
    fn test_paint_context_draw_path() {
        let mut ctx = PaintContext::new(800.0, 600.0);
        let points = vec![
            Point { x: 0.0, y: 0.0 },
            Point { x: 50.0, y: 100.0 },
            Point { x: 100.0, y: 0.0 },
        ];
        ctx.draw_path(&points, Color::rgb(255, 0, 0), 2.0);

        let commands = ctx.into_commands();
        assert_eq!(commands.len(), 1);

        if let PaintCommand::Path { points: p, .. } = &commands[0] {
            assert_eq!(p.len(), 3);
        } else {
            panic!("Expected Path command");
        }
    }

    #[test]
    fn test_paint_context_draw_text() {
        let mut ctx = PaintContext::new(800.0, 600.0);
        ctx.draw_text(10.0, 20.0, "Hello", "Arial", 16.0, Color::rgb(0, 0, 0));

        let commands = ctx.into_commands();
        assert_eq!(commands.len(), 1);

        if let PaintCommand::Text {
            text,
            font,
            font_size,
            ..
        } = &commands[0]
        {
            assert_eq!(text, "Hello");
            assert_eq!(font, "Arial");
            assert_eq!(*font_size, 16.0);
        } else {
            panic!("Expected Text command");
        }
    }

    #[test]
    fn test_paint_context_draw_image() {
        let mut ctx = PaintContext::new(800.0, 600.0);
        ctx.draw_image(0.0, 0.0, 100.0, 100.0, "/path/to/image.png");

        let commands = ctx.into_commands();
        assert_eq!(commands.len(), 1);

        if let PaintCommand::Image { path, .. } = &commands[0] {
            assert_eq!(path, "/path/to/image.png");
        } else {
            panic!("Expected Image command");
        }
    }

    #[test]
    fn test_paint_context_multiple_commands() {
        let mut ctx = PaintContext::new(800.0, 600.0);

        ctx.fill_rect(0.0, 0.0, 100.0, 100.0, Color::rgb(255, 0, 0));
        ctx.fill_circle(50.0, 50.0, 25.0, Color::rgb(0, 255, 0));
        ctx.draw_text(10.0, 10.0, "Test", "Arial", 12.0, Color::rgb(0, 0, 0));

        let commands = ctx.into_commands();
        assert_eq!(commands.len(), 3);
    }

    #[test]
    fn test_color_rgb() {
        let color = Color::rgb(255, 128, 64);
        assert_eq!(color.r, 1.0);
        assert_eq!(color.g, 128.0 / 255.0);
        assert_eq!(color.b, 64.0 / 255.0);
        assert_eq!(color.a, 1.0);
    }

    #[test]
    fn test_color_rgba() {
        let color = Color::rgba(255, 128, 64, 0.5);
        assert_eq!(color.r, 1.0);
        assert_eq!(color.g, 128.0 / 255.0);
        assert_eq!(color.b, 64.0 / 255.0);
        assert_eq!(color.a, 0.5);
    }

    #[test]
    fn test_color_transparent() {
        let color = Color::transparent();
        assert_eq!(color.r, 0.0);
        assert_eq!(color.g, 0.0);
        assert_eq!(color.b, 0.0);
        assert_eq!(color.a, 0.0);
    }

    #[test]
    fn test_point() {
        let point = Point { x: 10.0, y: 20.0 };
        assert_eq!(point.x, 10.0);
        assert_eq!(point.y, 20.0);
    }

    #[test]
    fn test_canvas_manager_new() {
        let manager = CanvasManager::new();
        assert!(manager.painters.is_empty());
    }

    #[test]
    fn test_canvas_manager_register_painter() {
        struct TestPainter;
        impl Painter for TestPainter {
            fn paint(&self, _ctx: &mut PaintContext, _data: &serde_json::Value) {}
        }

        let mut manager = CanvasManager::new();
        manager.register_painter("test-painter", TestPainter);

        assert!(manager.has_painter("test-painter"));
    }

    #[test]
    fn test_canvas_manager_paint() {
        struct TestPainter;
        impl Painter for TestPainter {
            fn paint(&self, ctx: &mut PaintContext, _data: &serde_json::Value) {
                ctx.fill_rect(0.0, 0.0, 10.0, 10.0, Color::rgb(255, 0, 0));
            }
        }

        let mut manager = CanvasManager::new();
        manager.register_painter("test-painter", TestPainter);

        let mut ctx = PaintContext::new(100.0, 100.0);
        let result = manager.paint("test-painter", &mut ctx, &serde_json::json!({}));

        assert!(result);
        assert_eq!(ctx.commands.len(), 1);
    }

    #[test]
    fn test_canvas_manager_paint_nonexistent() {
        let manager = CanvasManager::new();

        let mut ctx = PaintContext::new(100.0, 100.0);
        let result = manager.paint("nonexistent", &mut ctx, &serde_json::json!({}));

        assert!(!result);
    }

    #[test]
    fn test_canvas_manager_has_painter() {
        struct TestPainter;
        impl Painter for TestPainter {
            fn paint(&self, _ctx: &mut PaintContext, _data: &serde_json::Value) {}
        }

        let mut manager = CanvasManager::new();
        assert!(!manager.has_painter("test"));

        manager.register_painter("test", TestPainter);
        assert!(manager.has_painter("test"));
    }
}
