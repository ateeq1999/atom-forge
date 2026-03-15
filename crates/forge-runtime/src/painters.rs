//! First-party example painters for `@canvas`.
//!
//! Register these with [`CanvasManager`] to use them in templates:
//!
//! ```rust,ignore
//! canvas_manager.register_painter("sparkline", SparklinePainter);
//! canvas_manager.register_painter("heatmap", HeatMapPainter);
//! canvas_manager.register_painter("icon", IconPainter);
//! ```
//!
//! Template usage:
//! ```atom
//! @canvas(painter="sparkline", width=200, height=60, data={values: [1,4,2,8,5,9]})
//! @canvas(painter="heatmap", width=160, height=160, data={cells: [[1,2],[3,4]]})
//! @canvas(painter="icon", width=24, height=24, data={name: "check"})
//! ```

use crate::canvas::{Color, PaintContext, Painter};

// ---------------------------------------------------------------------------
// SparklinePainter
// ---------------------------------------------------------------------------

/// Draws a simple line-chart sparkline.
///
/// **Data shape**: `{ "values": [f64, ...], "color"?: "#rrggbb", "line_width"?: f32 }`
pub struct SparklinePainter;

impl Painter for SparklinePainter {
    fn paint(&self, ctx: &mut PaintContext, data: &serde_json::Value) {
        let values: Vec<f64> = data["values"]
            .as_array()
            .map(|arr| arr.iter().filter_map(|v| v.as_f64()).collect())
            .unwrap_or_default();

        if values.len() < 2 {
            return;
        }

        let color = parse_hex_color(
            data["color"].as_str().unwrap_or("#3b82f6"),
            1.0,
        );
        let line_width = data["line_width"].as_f64().unwrap_or(2.0) as f32;

        let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let range = (max - min).max(1.0);

        let w = ctx.width();
        let h = ctx.height();
        let pad = line_width * 2.0;

        let x_step = (w - pad * 2.0) / (values.len() - 1) as f32;

        let points: Vec<crate::canvas::Point> = values
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let x = pad + i as f32 * x_step;
                let y = h - pad - ((v - min) / range) as f32 * (h - pad * 2.0);
                crate::canvas::Point { x, y }
            })
            .collect();

        ctx.draw_path(&points, color, line_width);

        // Gradient fill beneath the line (draw thin vertical lines).
        let fill_color = Color::rgba(
            (color.r * 255.0) as u8,
            (color.g * 255.0) as u8,
            (color.b * 255.0) as u8,
            0.15,
        );
        for p in &points {
            ctx.draw_line(p.x, p.y, p.x, h - pad, fill_color.clone(), 1.0);
        }
    }
}

// ---------------------------------------------------------------------------
// HeatMapPainter
// ---------------------------------------------------------------------------

/// Draws a 2-D heat-map grid.
///
/// **Data shape**: `{ "cells": [[f64, ...], ...], "low_color"?: "#rrggbb", "high_color"?: "#rrggbb" }`
pub struct HeatMapPainter;

impl Painter for HeatMapPainter {
    fn paint(&self, ctx: &mut PaintContext, data: &serde_json::Value) {
        let rows: Vec<Vec<f64>> = data["cells"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .map(|row| {
                        row.as_array()
                            .map(|r| r.iter().filter_map(|v| v.as_f64()).collect())
                            .unwrap_or_default()
                    })
                    .collect()
            })
            .unwrap_or_default();

        if rows.is_empty() {
            return;
        }

        let low_color = parse_hex_color(
            data["low_color"].as_str().unwrap_or("#dbeafe"),
            1.0,
        );
        let high_color = parse_hex_color(
            data["high_color"].as_str().unwrap_or("#1d4ed8"),
            1.0,
        );

        let num_rows = rows.len() as f32;
        let num_cols = rows.iter().map(|r| r.len()).max().unwrap_or(1) as f32;

        let cell_w = ctx.width() / num_cols;
        let cell_h = ctx.height() / num_rows;

        // Find global min/max.
        let all_values: Vec<f64> = rows.iter().flat_map(|r| r.iter().cloned()).collect();
        let min = all_values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = all_values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let range = (max - min).max(1.0);

        for (ri, row) in rows.iter().enumerate() {
            for (ci, &val) in row.iter().enumerate() {
                let t = ((val - min) / range) as f32;
                let color = lerp_color(&low_color, &high_color, t);
                let x = ci as f32 * cell_w;
                let y = ri as f32 * cell_h;
                ctx.fill_rect(x, y, cell_w - 1.0, cell_h - 1.0, color);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// IconPainter
// ---------------------------------------------------------------------------

/// Draws a named vector icon using hard-coded path data.
///
/// **Data shape**: `{ "name": "check" | "cross" | "arrow-right" | "star" | "circle", "color"?: "#rrggbb" }`
pub struct IconPainter;

impl Painter for IconPainter {
    fn paint(&self, ctx: &mut PaintContext, data: &serde_json::Value) {
        let name = data["name"].as_str().unwrap_or("circle");
        let color = parse_hex_color(data["color"].as_str().unwrap_or("#374151"), 1.0);
        let w = ctx.width();
        let h = ctx.height();
        let cx = w / 2.0;
        let cy = h / 2.0;
        let r = w.min(h) / 2.0 * 0.8;

        match name {
            "check" => {
                let pts = vec![
                    crate::canvas::Point { x: cx - r * 0.6, y: cy },
                    crate::canvas::Point { x: cx - r * 0.1, y: cy + r * 0.5 },
                    crate::canvas::Point { x: cx + r * 0.6, y: cy - r * 0.5 },
                ];
                ctx.draw_path(&pts, color, w * 0.1);
            }
            "cross" => {
                ctx.draw_line(cx - r, cy - r, cx + r, cy + r, color.clone(), w * 0.1);
                ctx.draw_line(cx + r, cy - r, cx - r, cy + r, color, w * 0.1);
            }
            "arrow-right" => {
                ctx.draw_line(cx - r, cy, cx + r * 0.5, cy, color.clone(), w * 0.1);
                let head = vec![
                    crate::canvas::Point { x: cx + r * 0.5, y: cy - r * 0.4 },
                    crate::canvas::Point { x: cx + r, y: cy },
                    crate::canvas::Point { x: cx + r * 0.5, y: cy + r * 0.4 },
                ];
                ctx.draw_path(&head, color, w * 0.1);
            }
            "star" => {
                let pts: Vec<crate::canvas::Point> = (0..5)
                    .flat_map(|i| {
                        let outer_angle = std::f32::consts::PI / 2.0
                            + 2.0 * std::f32::consts::PI * i as f32 / 5.0;
                        let inner_angle = outer_angle + std::f32::consts::PI / 5.0;
                        vec![
                            crate::canvas::Point {
                                x: cx + r * outer_angle.cos(),
                                y: cy - r * outer_angle.sin(),
                            },
                            crate::canvas::Point {
                                x: cx + r * 0.4 * inner_angle.cos(),
                                y: cy - r * 0.4 * inner_angle.sin(),
                            },
                        ]
                    })
                    .collect();
                ctx.draw_path(&pts, color, w * 0.08);
            }
            "circle" | _ => {
                ctx.stroke_circle(cx, cy, r, color, w * 0.1);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Parse a 6-digit hex color string (`#rrggbb`) into a [`Color`].
fn parse_hex_color(hex: &str, alpha: f32) -> Color {
    let hex = hex.trim_start_matches('#');
    if hex.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&hex[0..2], 16),
            u8::from_str_radix(&hex[2..4], 16),
            u8::from_str_radix(&hex[4..6], 16),
        ) {
            return Color::rgba(r, g, b, alpha);
        }
    }
    Color::rgba(59, 130, 246, alpha) // fallback: blue-500
}

/// Linear interpolate between two colours.
fn lerp_color(a: &Color, b: &Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let r = (a.r + (b.r - a.r) * t).clamp(0.0, 1.0);
    let g = (a.g + (b.g - a.g) * t).clamp(0.0, 1.0);
    let bl = (a.b + (b.b - a.b) * t).clamp(0.0, 1.0);
    let alpha = (a.a + (b.a - a.a) * t).clamp(0.0, 1.0);
    Color { r, g, b: bl, a: alpha }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::{CanvasManager, PaintCommand, PaintContext};

    fn make_ctx() -> PaintContext {
        PaintContext::new(200.0, 60.0)
    }

    #[test]
    fn test_sparkline_needs_two_points() {
        let mut ctx = make_ctx();
        SparklinePainter.paint(&mut ctx, &serde_json::json!({ "values": [5.0] }));
        assert!(ctx.into_commands().is_empty());
    }

    #[test]
    fn test_sparkline_emits_path() {
        let mut ctx = make_ctx();
        SparklinePainter.paint(
            &mut ctx,
            &serde_json::json!({ "values": [1.0, 3.0, 2.0, 5.0] }),
        );
        let cmds = ctx.into_commands();
        assert!(!cmds.is_empty());
        assert!(cmds.iter().any(|c| matches!(c, PaintCommand::Path { .. })));
    }

    #[test]
    fn test_heatmap_emits_rects() {
        let mut ctx = PaintContext::new(160.0, 160.0);
        HeatMapPainter.paint(
            &mut ctx,
            &serde_json::json!({ "cells": [[1.0, 2.0], [3.0, 4.0]] }),
        );
        let cmds = ctx.into_commands();
        let rect_count = cmds
            .iter()
            .filter(|c| matches!(c, PaintCommand::FillRect { .. }))
            .count();
        assert_eq!(rect_count, 4);
    }

    #[test]
    fn test_heatmap_empty_data() {
        let mut ctx = PaintContext::new(100.0, 100.0);
        HeatMapPainter.paint(&mut ctx, &serde_json::json!({ "cells": [] }));
        assert!(ctx.into_commands().is_empty());
    }

    #[test]
    fn test_icon_check() {
        let mut ctx = PaintContext::new(24.0, 24.0);
        IconPainter.paint(&mut ctx, &serde_json::json!({ "name": "check" }));
        let cmds = ctx.into_commands();
        assert!(cmds.iter().any(|c| matches!(c, PaintCommand::Path { .. })));
    }

    #[test]
    fn test_icon_cross() {
        let mut ctx = PaintContext::new(24.0, 24.0);
        IconPainter.paint(&mut ctx, &serde_json::json!({ "name": "cross" }));
        let cmds = ctx.into_commands();
        let line_count = cmds
            .iter()
            .filter(|c| matches!(c, PaintCommand::Line { .. }))
            .count();
        assert_eq!(line_count, 2);
    }

    #[test]
    fn test_icon_circle_fallback() {
        let mut ctx = PaintContext::new(24.0, 24.0);
        IconPainter.paint(&mut ctx, &serde_json::json!({ "name": "unknown" }));
        let cmds = ctx.into_commands();
        assert!(cmds.iter().any(|c| matches!(c, PaintCommand::StrokeCircle { .. })));
    }

    #[test]
    fn test_register_painters_in_manager() {
        let mut mgr = CanvasManager::new();
        mgr.register_painter("sparkline", SparklinePainter);
        mgr.register_painter("heatmap", HeatMapPainter);
        mgr.register_painter("icon", IconPainter);
        assert!(mgr.has_painter("sparkline"));
        assert!(mgr.has_painter("heatmap"));
        assert!(mgr.has_painter("icon"));
    }

    #[test]
    fn test_parse_hex_color_valid() {
        let c = parse_hex_color("#3b82f6", 1.0);
        assert!((c.r - 59.0 / 255.0).abs() < 0.01);
        assert!((c.g - 130.0 / 255.0).abs() < 0.01);
        assert!((c.b - 246.0 / 255.0).abs() < 0.01);
    }

    #[test]
    fn test_lerp_color() {
        let a = Color::rgb(0, 0, 0);
        let b = Color::rgb(255, 255, 255);
        let mid = lerp_color(&a, &b, 0.5);
        assert!((mid.r - 0.5).abs() < 0.01);
        assert!((mid.g - 0.5).abs() < 0.01);
        assert!((mid.b - 0.5).abs() < 0.01);
    }
}
