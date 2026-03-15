use std::collections::HashMap;
use std::sync::Arc;
use taffy::prelude::*;
use wgpu::{Device, Queue, SurfaceConfiguration, TextureFormat};
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::EventLoop;
use anyhow::{Result, anyhow};

pub mod layout;
pub mod gpu;
pub mod text;

pub use layout::*;
pub use gpu::*;
pub use text::*;

#[derive(Debug, Clone)]
pub struct RenderConfig {
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub title: String,
    pub resizable: bool,
    pub decorations: bool,
    pub transparent: bool,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            width: 800,
            height: 600,
            scale_factor: 1.0,
            title: "Atom Forge".to_string(),
            resizable: true,
            decorations: true,
            transparent: false,
        }
    }
}

pub struct RenderContext {
    pub taffy: TaffyTree,
    pub node_map: HashMap<NodeId, WidgetId>,
    pub widget_map: HashMap<WidgetId, NodeId>,
}

impl RenderContext {
    pub fn new() -> Self {
        Self {
            taffy: TaffyTree::new(),
            node_map: HashMap::new(),
            widget_map: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WidgetId(u64);

impl WidgetId {
    pub fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        WidgetId(COUNTER.fetch_add(1, Ordering::SeqCst))
    }
}

impl Default for WidgetId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub enum LayoutStyle {
    Block,
    Flex(FlexStyle),
    Grid(GridStyle),
}

#[derive(Debug, Clone, Default)]
pub struct FlexStyle {
    pub direction: Option<taffy::FlexDirection>,
    pub wrap: Option<taffy::FlexWrap>,
    pub justify_content: Option<taffy::JustifyContent>,
    pub align_items: Option<taffy::AlignItems>,
    pub align_self: Option<taffy::AlignSelf>,
    pub gap: Option<f32>,
    pub padding: Option<taffy::Rect<taffy::LengthPercentage>>,
    pub margin: Option<taffy::Rect<taffy::LengthPercentageAuto>>,
    pub width: Option<taffy::Dimension>,
    pub height: Option<taffy::Dimension>,
    pub min_width: Option<taffy::Dimension>,
    pub min_height: Option<taffy::Dimension>,
    pub max_width: Option<taffy::Dimension>,
    pub max_height: Option<taffy::Dimension>,
}

#[derive(Debug, Clone, Default)]
pub struct GridStyle {
    pub template_rows: Option<Vec<taffy::TrackSizingFunction>>,
    pub template_columns: Option<Vec<taffy::TrackSizingFunction>>,
    pub row_gap: Option<taffy::LengthPercentage>,
    pub column_gap: Option<taffy::LengthPercentage>,
    pub padding: Option<taffy::Rect<taffy::LengthPercentage>>,
    pub margin: Option<taffy::Rect<taffy::LengthPercentageAuto>>,
    pub width: Option<taffy::Dimension>,
    pub height: Option<taffy::Dimension>,
}

pub struct LayoutNode {
    pub id: WidgetId,
    pub style: LayoutStyle,
    pub children: Vec<LayoutNode>,
    pub text_content: Option<String>,
    pub background_color: Option<[f32; 4]>,
    pub border_color: Option<[f32; 4]>,
    pub border_width: Option<taffy::Rect<f32>>,
    pub border_radius: Option<taffy::Rect<f32>>,
}

impl LayoutNode {
    pub fn new(id: WidgetId) -> Self {
        Self {
            id,
            style: LayoutStyle::Block,
            children: Vec::new(),
            text_content: None,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: None,
        }
    }

    pub fn with_style(mut self, style: LayoutStyle) -> Self {
        self.style = style;
        self
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text_content = Some(text.into());
        self
    }

    pub fn with_background_color(mut self, color: [f32; 4]) -> Self {
        self.background_color = Some(color);
        self
    }

    pub fn with_border(mut self, color: [f32; 4], width: f32) -> Self {
        self.border_color = Some(color);
        self.border_width = Some(taffy::Rect {
            left: width,
            right: width,
            top: width,
            bottom: width,
        });
        self
    }

    pub fn with_border_radius(mut self, radius: f32) -> Self {
        self.border_radius = Some(taffy::Rect {
            left: radius,
            right: radius,
            top: radius,
            bottom: radius,
        });
        self
    }
}

pub struct LayoutEngine {
    taffy: TaffyTree,
    nodes: HashMap<WidgetId, NodeId>,
    root: Option<NodeId>,
}

impl LayoutEngine {
    pub fn new() -> Self {
        Self {
            taffy: TaffyTree::new(),
            nodes: HashMap::new(),
            root: None,
        }
    }

    pub fn compute_layout(&mut self, tree: &LayoutNode) -> Result<()> {
        let root = self.build_tree(tree)?;
        self.root = Some(root);
        self.taffy.compute_layout(root, Size::MAX_CONTENT)
            .map_err(|e| anyhow!("Layout computation failed: {:?}", e))?;
        Ok(())
    }

    fn build_tree(&mut self, node: &LayoutNode) -> Result<NodeId> {
        let style = self.node_style(node);
        let mut child_nodes: Vec<NodeId> = Vec::new();
        for c in &node.children {
            child_nodes.push(self.build_tree(c)?);
        }

        let taffy_node = self.taffy.new_with_children(style, &child_nodes)
            .map_err(|e| anyhow!("Failed to create node: {:?}", e))?;

        self.nodes.insert(node.id, taffy_node);
        Ok(taffy_node)
    }

    fn node_style(&self, node: &LayoutNode) -> taffy::Style {
        let mut style = taffy::Style::default();

        match &node.style {
            LayoutStyle::Block => {}
            LayoutStyle::Flex(flex) => {
                style.display = taffy::Display::Flex;
                style.flex_direction = flex.direction.unwrap_or(taffy::FlexDirection::Row);
                style.flex_wrap = flex.wrap.unwrap_or(taffy::FlexWrap::NoWrap);
                style.justify_content = flex.justify_content;
                style.align_items = flex.align_items;
                style.align_self = flex.align_self;
                style.gap = flex.gap
                    .map(|g| taffy::Size {
                        width: taffy::LengthPercentage::Length(g),
                        height: taffy::LengthPercentage::Length(g),
                    })
                    .unwrap_or(taffy::Size {
                        width: taffy::LengthPercentage::Length(0.0),
                        height: taffy::LengthPercentage::Length(0.0),
                    });
                style.padding = flex.padding.unwrap_or(taffy::Rect {
                    left: taffy::LengthPercentage::Length(0.0),
                    right: taffy::LengthPercentage::Length(0.0),
                    top: taffy::LengthPercentage::Length(0.0),
                    bottom: taffy::LengthPercentage::Length(0.0),
                });
                style.margin = flex.margin.unwrap_or(taffy::Rect {
                    left: taffy::LengthPercentageAuto::Length(0.0),
                    right: taffy::LengthPercentageAuto::Length(0.0),
                    top: taffy::LengthPercentageAuto::Length(0.0),
                    bottom: taffy::LengthPercentageAuto::Length(0.0),
                });
                style.size = taffy::Size {
                    width: flex.width.unwrap_or(taffy::Dimension::Auto),
                    height: flex.height.unwrap_or(taffy::Dimension::Auto),
                };
                style.min_size = taffy::Size {
                    width: flex.min_width.unwrap_or(taffy::Dimension::Auto),
                    height: flex.min_height.unwrap_or(taffy::Dimension::Auto),
                };
                style.max_size = taffy::Size {
                    width: flex.max_width.unwrap_or(taffy::Dimension::Auto),
                    height: flex.max_height.unwrap_or(taffy::Dimension::Auto),
                };
            }
            LayoutStyle::Grid(grid) => {
                style.display = taffy::Display::Grid;
                style.grid_template_rows = grid.template_rows.clone().unwrap_or_default();
                style.grid_template_columns = grid.template_columns.clone().unwrap_or_default();
                style.gap = taffy::Size {
                    width: grid.row_gap.unwrap_or(taffy::LengthPercentage::Length(0.0)),
                    height: grid.column_gap.unwrap_or(taffy::LengthPercentage::Length(0.0)),
                };
                style.padding = grid.padding.unwrap_or(taffy::Rect {
                    left: taffy::LengthPercentage::Length(0.0),
                    right: taffy::LengthPercentage::Length(0.0),
                    top: taffy::LengthPercentage::Length(0.0),
                    bottom: taffy::LengthPercentage::Length(0.0),
                });
                style.margin = grid.margin.unwrap_or(taffy::Rect {
                    left: taffy::LengthPercentageAuto::Length(0.0),
                    right: taffy::LengthPercentageAuto::Length(0.0),
                    top: taffy::LengthPercentageAuto::Length(0.0),
                    bottom: taffy::LengthPercentageAuto::Length(0.0),
                });
                style.size = taffy::Size {
                    width: grid.width.unwrap_or(taffy::Dimension::Auto),
                    height: grid.height.unwrap_or(taffy::Dimension::Auto),
                };
            }
        }

        if let Some(border_width) = node.border_width {
            style.border = taffy::Rect {
                left: taffy::LengthPercentage::Length(border_width.left),
                right: taffy::LengthPercentage::Length(border_width.right),
                top: taffy::LengthPercentage::Length(border_width.top),
                bottom: taffy::LengthPercentage::Length(border_width.bottom),
            };
        }

        style
    }

    pub fn layout(&self, id: WidgetId) -> Option<taffy::Layout> {
        self.nodes.get(&id).and_then(|node| {
            self.taffy.layout(*node).ok().map(|l| *l)
        })
    }

    pub fn root_layout(&self) -> Option<taffy::Layout> {
        self.root.and_then(|root| {
            self.taffy.layout(root).ok().map(|l| *l)
        })
    }
}

impl Default for LayoutEngine {
    fn default() -> Self {
        Self::new()
    }
}

pub struct RenderFrame {
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub damage_regions: Vec<DamageRegion>,
    pub vsync: bool,
}

#[derive(Debug, Clone)]
pub struct DamageRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl RenderFrame {
    pub fn new(width: u32, height: u32, scale_factor: f64) -> Self {
        Self {
            width,
            height,
            scale_factor,
            damage_regions: vec![DamageRegion {
                x: 0,
                y: 0,
                width,
                height,
            }],
            vsync: true,
        }
    }

    pub fn add_damage(&mut self, region: DamageRegion) {
        self.damage_regions.push(region);
    }

    pub fn mark_dirty(&mut self, x: u32, y: u32, width: u32, height: u32) {
        self.add_damage(DamageRegion { x, y, width, height });
    }
}

pub struct RenderLoop {
    event_loop: Option<EventLoop<()>>,
    running: bool,
}

impl RenderLoop {
    pub fn new() -> Self {
        Self {
            event_loop: None,
            running: false,
        }
    }

    pub fn start(&mut self) -> Result<()> {
        let event_loop = EventLoop::new()
            .map_err(|e| anyhow!("Failed to create event loop: {:?}", e))?;

        self.event_loop = Some(event_loop);
        self.running = true;
        Ok(())
    }

    pub fn stop(&mut self) {
        self.running = false;
    }

    pub fn is_running(&self) -> bool {
        self.running
    }
}

impl Default for RenderLoop {
    fn default() -> Self {
        Self::new()
    }
}

pub struct RenderStats {
    pub frame_count: u64,
    pub total_frame_time_ms: f64,
    pub layout_time_ms: f64,
    pub paint_time_ms: f64,
    pub composite_time_ms: f64,
}

impl RenderStats {
    pub fn new() -> Self {
        Self {
            frame_count: 0,
            total_frame_time_ms: 0.0,
            layout_time_ms: 0.0,
            paint_time_ms: 0.0,
            composite_time_ms: 0.0,
        }
    }

    pub fn average_frame_time(&self) -> f64 {
        if self.frame_count > 0 {
            self.total_frame_time_ms / self.frame_count as f64
        } else {
            0.0
        }
    }

    pub fn fps(&self) -> f64 {
        let avg = self.average_frame_time();
        if avg > 0.0 {
            1000.0 / avg
        } else {
            0.0
        }
    }
}

impl Default for RenderStats {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_widget_id_generation() {
        let id1 = WidgetId::new();
        let id2 = WidgetId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_layout_node_creation() {
        let node = LayoutNode::new(WidgetId::new())
            .with_text("Hello")
            .with_background_color([1.0, 0.0, 0.0, 1.0])
            .with_border([0.0, 0.0, 0.0, 1.0], 1.0)
            .with_border_radius(4.0);

        assert_eq!(node.text_content, Some("Hello".to_string()));
        assert_eq!(node.background_color, Some([1.0, 0.0, 0.0, 1.0]));
        assert!(node.border_color.is_some());
        assert!(node.border_radius.is_some());
    }

    #[test]
    fn test_flex_style() {
        let flex = FlexStyle {
            direction: Some(taffy::FlexDirection::Column),
            wrap: Some(taffy::FlexWrap::Wrap),
            justify_content: Some(taffy::JustifyContent::Center),
            align_items: Some(taffy::AlignItems::FlexStart),
            ..Default::default()
        };

        let node = LayoutNode::new(WidgetId::new())
            .with_style(LayoutStyle::Flex(flex));

        if let LayoutStyle::Flex(f) = &node.style {
            assert_eq!(f.direction, Some(taffy::FlexDirection::Column));
            assert_eq!(f.wrap, Some(taffy::FlexWrap::Wrap));
        } else {
            panic!("Expected Flex style");
        }
    }

    #[test]
    fn test_grid_style() {
        let grid = GridStyle {
            template_rows: Some(vec![
                taffy::TrackSizingFunction::Single(taffy::NonRepeatedTrackSizingFunction {
                    min: taffy::MinTrackSizingFunction::Auto,
                    max: taffy::MaxTrackSizingFunction::Fraction(1.0),
                }),
                taffy::TrackSizingFunction::Single(taffy::NonRepeatedTrackSizingFunction {
                    min: taffy::MinTrackSizingFunction::Auto,
                    max: taffy::MaxTrackSizingFunction::Fraction(2.0),
                }),
            ]),
            template_columns: Some(vec![
                taffy::TrackSizingFunction::Single(taffy::NonRepeatedTrackSizingFunction {
                    min: taffy::MinTrackSizingFunction::Auto,
                    max: taffy::MaxTrackSizingFunction::Fraction(1.0),
                }),
            ]),
            row_gap: Some(taffy::LengthPercentage::Length(8.0)),
            column_gap: Some(taffy::LengthPercentage::Length(8.0)),
            ..Default::default()
        };

        let node = LayoutNode::new(WidgetId::new())
            .with_style(LayoutStyle::Grid(grid));

        if let LayoutStyle::Grid(g) = &node.style {
            assert!(g.template_rows.is_some());
            assert!(g.template_columns.is_some());
        } else {
            panic!("Expected Grid style");
        }
    }

    #[test]
    fn test_layout_engine_basic() {
        let mut engine = LayoutEngine::new();

        let tree = LayoutNode::new(WidgetId::new())
            .with_style(LayoutStyle::Flex(FlexStyle {
                direction: Some(taffy::FlexDirection::Column),
                ..Default::default()
            }));

        let result = engine.compute_layout(&tree);
        assert!(result.is_ok());
    }

    #[test]
    fn test_layout_engine_nested() {
        let mut engine = LayoutEngine::new();

        let child1 = LayoutNode::new(WidgetId::new())
            .with_text("Child 1")
            .with_style(LayoutStyle::Flex(FlexStyle {
                direction: Some(taffy::FlexDirection::Row),
                ..Default::default()
            }));

        let child2 = LayoutNode::new(WidgetId::new())
            .with_text("Child 2");

        let tree = LayoutNode::new(WidgetId::new())
            .with_style(LayoutStyle::Flex(FlexStyle {
                direction: Some(taffy::FlexDirection::Column),
                ..Default::default()
            }))
            .with_background_color([0.9, 0.9, 0.9, 1.0]);

        let mut tree = tree;
        tree.children.push(child1);
        tree.children.push(child2);

        let result = engine.compute_layout(&tree);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_stats() {
        let mut stats = RenderStats::new();
        stats.frame_count = 60;
        stats.total_frame_time_ms = 1000.0;

        assert_eq!(stats.average_frame_time(), 1000.0 / 60.0);
        assert!((stats.fps() - 60.0).abs() < 0.1);
    }

    #[test]
    fn test_render_frame_damage() {
        let mut frame = RenderFrame::new(800, 600, 1.0);

        assert_eq!(frame.damage_regions.len(), 1);

        frame.mark_dirty(10, 10, 100, 100);

        assert_eq!(frame.damage_regions.len(), 2);
    }

    #[test]
    fn test_render_config_defaults() {
        let config = RenderConfig::default();

        assert_eq!(config.width, 800);
        assert_eq!(config.height, 600);
        assert_eq!(config.title, "Atom Forge");
        assert!(config.resizable);
        assert!(config.decorations);
        assert!(!config.transparent);
    }

    #[test]
    fn test_render_config_custom() {
        let config = RenderConfig {
            width: 1024,
            height: 768,
            scale_factor: 2.0,
            title: "Test App".to_string(),
            resizable: false,
            decorations: false,
            transparent: true,
        };

        assert_eq!(config.width, 1024);
        assert_eq!(config.height, 768);
        assert_eq!(config.title, "Test App");
        assert!(!config.resizable);
        assert!(!config.decorations);
        assert!(config.transparent);
    }

    #[test]
    fn test_render_loop_creation() {
        let loop_state = RenderLoop::new();
        assert!(!loop_state.is_running());
    }

    #[test]
    fn test_render_loop_start_stop() {
        let mut loop_state = RenderLoop::new();
        loop_state.start().unwrap();
        assert!(loop_state.is_running());

        loop_state.stop();
        assert!(!loop_state.is_running());
    }
}
