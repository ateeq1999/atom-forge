use crate::renderer::{FlexStyle, GridStyle, LayoutNode, LayoutStyle, WidgetId};
use std::collections::HashMap;
use taffy::prelude::*;

pub struct LayoutManager {
    taffy: TaffyTree,
    nodes: HashMap<WidgetId, NodeId>,
    reverse_map: HashMap<NodeId, WidgetId>,
}

impl LayoutManager {
    pub fn new() -> Self {
        Self {
            taffy: TaffyTree::new(),
            nodes: HashMap::new(),
            reverse_map: HashMap::new(),
        }
    }

    pub fn compute(&mut self, tree: &LayoutNode) -> Result<(), taffy::TaffyError> {
        let root = self.build_tree(tree)?;
        self.taffy
            .compute_layout(root, Size::MAX_CONTENT)?;
        Ok(())
    }

    fn build_tree(&mut self, node: &LayoutNode) -> Result<NodeId, taffy::TaffyError> {
        let style = self.convert_style(node);
        let children: Result<Vec<NodeId>, taffy::TaffyError> =
            node.children.iter().map(|c| self.build_tree(c)).collect();

        let child_nodes = children?;
        let taffy_node = self.taffy.new_with_children(style, &child_nodes)?;

        self.nodes.insert(node.id, taffy_node);
        self.reverse_map.insert(taffy_node, node.id);

        Ok(taffy_node)
    }

    fn convert_style(&self, node: &LayoutNode) -> Style {
        let mut style = Style::default();

        match &node.style {
            LayoutStyle::Block => {
                style.display = Display::Block;
            }
            LayoutStyle::Flex(flex) => {
                style.display = Display::Flex;
                style.flex_direction = flex.direction.unwrap_or(FlexDirection::Row);
                style.flex_wrap = flex.wrap.unwrap_or(FlexWrap::NoWrap);
                style.justify_content = flex.justify_content;
                style.align_items = flex.align_items;
                style.align_self = flex.align_self;

                if let Some(gap) = flex.gap {
                    style.gap = Size {
                        width: LengthPercentage::Length(gap),
                        height: LengthPercentage::Length(gap),
                    };
                }

                if let Some(padding) = &flex.padding {
                    style.padding = *padding;
                }

                if let Some(margin) = &flex.margin {
                    style.margin = *margin;
                }

                style.size = Size {
                    width: flex.width.unwrap_or(Dimension::Auto),
                    height: flex.height.unwrap_or(Dimension::Auto),
                };

                style.min_size = Size {
                    width: flex.min_width.unwrap_or(Dimension::Auto),
                    height: flex.min_height.unwrap_or(Dimension::Auto),
                };

                style.max_size = Size {
                    width: flex.max_width.unwrap_or(Dimension::Auto),
                    height: flex.max_height.unwrap_or(Dimension::Auto),
                };
            }
            LayoutStyle::Grid(grid) => {
                style.display = Display::Grid;

                if let Some(rows) = &grid.template_rows {
                    style.grid_template_rows = rows.clone();
                }

                if let Some(cols) = &grid.template_columns {
                    style.grid_template_columns = cols.clone();
                }

                style.gap = Size {
                    width: grid.row_gap.unwrap_or(LengthPercentage::Length(0.0)),
                    height: grid.column_gap.unwrap_or(LengthPercentage::Length(0.0)),
                };

                if let Some(padding) = &grid.padding {
                    style.padding = *padding;
                }

                if let Some(margin) = &grid.margin {
                    style.margin = *margin;
                }

                style.size = Size {
                    width: grid.width.unwrap_or(Dimension::Auto),
                    height: grid.height.unwrap_or(Dimension::Auto),
                };
            }
        }

        if let Some(border_width) = node.border_width {
            style.border = Rect {
                left: LengthPercentage::Length(border_width.left),
                right: LengthPercentage::Length(border_width.right),
                top: LengthPercentage::Length(border_width.top),
                bottom: LengthPercentage::Length(border_width.bottom),
            };
        }

        style
    }

    pub fn layout(&self, id: WidgetId) -> Option<Layout> {
        self.nodes
            .get(&id)
            .and_then(|node| self.taffy.layout(*node).ok().map(|l| *l))
    }

    pub fn all_layouts(&self) -> HashMap<WidgetId, Layout> {
        let mut result = HashMap::new();
        for (id, node) in &self.nodes {
            if let Ok(layout) = self.taffy.layout(*node) {
                result.insert(*id, *layout);
            }
        }
        result
    }

    pub fn total_size(&self) -> Option<Size<f32>> {
        self.nodes
            .keys()
            .next()
            .and_then(|root_id| self.layout(*root_id).map(|l| l.size))
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
        self.reverse_map.clear();
    }
}

impl Default for LayoutManager {
    fn default() -> Self {
        Self::new()
    }
}

pub fn flex_layout(direction: FlexDirection) -> FlexStyle {
    FlexStyle {
        direction: Some(direction),
        ..Default::default()
    }
}

pub fn flex_col() -> FlexStyle {
    flex_layout(FlexDirection::Column)
}

pub fn flex_row() -> FlexStyle {
    flex_layout(FlexDirection::Row)
}

pub fn grid() -> GridStyle {
    GridStyle::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layout_manager_new() {
        let manager = LayoutManager::new();
        assert!(manager.nodes.is_empty());
    }

    #[test]
    fn test_flex_helpers() {
        let col = flex_col();
        assert_eq!(col.direction, Some(FlexDirection::Column));

        let row = flex_row();
        assert_eq!(row.direction, Some(FlexDirection::Row));
    }

    #[test]
    fn test_layout_node_tree() {
        let mut manager = LayoutManager::new();

        let child = LayoutNode::new(WidgetId::new()).with_text("Child");

        let mut parent = LayoutNode::new(WidgetId::new()).with_style(flex_col());
        parent.children.push(child);

        manager.compute(&parent).unwrap();

        let layouts = manager.all_layouts();
        assert!(!layouts.is_empty());
    }
}
