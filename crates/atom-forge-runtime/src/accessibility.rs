//! Accessibility - AccessKit integration

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Role {
    Button,
    TextInput,
    CheckBox,
    ComboBox,
    Grid,
    Dialog,
    MenuItem,
    Menu,
    Slider,
    RadioButton,
    Link,
    Image,
    StaticText,
    Group,
    Window,
    Application,
    Document,
    Toolbar,
    StatusBar,
    Table,
    TableHeader,
    TableRow,
    Cell,
    Pane,
    List,
    ListItem,
    Tree,
    TreeItem,
    Tab,
    TabList,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibilityNode {
    pub id: String,
    pub role: Role,
    pub label: Option<String>,
    pub description: Option<String>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub disabled: bool,
    pub focused: bool,
    pub expanded: Option<bool>,
    pub checked: Option<bool>,
    pub children: Vec<String>,
    pub keyboard_shortcut: Option<String>,
    pub default_action: Option<String>,
}

impl AccessibilityNode {
    pub fn new(id: &str, role: Role) -> Self {
        Self {
            id: id.to_string(),
            role,
            label: None,
            description: None,
            value: None,
            placeholder: None,
            disabled: false,
            focused: false,
            expanded: None,
            checked: None,
            children: Vec::new(),
            keyboard_shortcut: None,
            default_action: None,
        }
    }

    pub fn label(mut self, label: &str) -> Self {
        self.label = Some(label.to_string());
        self
    }

    pub fn description(mut self, description: &str) -> Self {
        self.description = Some(description.to_string());
        self
    }

    pub fn value(mut self, value: &str) -> Self {
        self.value = Some(value.to_string());
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn add_child(&mut self, child_id: &str) {
        self.children.push(child_id.to_string());
    }
}

pub struct AccessibilityTree {
    nodes: Vec<AccessibilityNode>,
    focus_order: Vec<String>,
    focused_node: Option<String>,
}

impl AccessibilityTree {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            focus_order: Vec::new(),
            focused_node: None,
        }
    }

    pub fn add_node(&mut self, node: AccessibilityNode) {
        if node.focused {
            self.focused_node = Some(node.id.clone());
        }
        self.focus_order.push(node.id.clone());
        self.nodes.push(node);
    }

    pub fn get_node(&self, id: &str) -> Option<&AccessibilityNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn get_focused(&self) -> Option<&AccessibilityNode> {
        self.focused_node.as_ref().and_then(|id| self.get_node(id))
    }

    pub fn focus_next(&mut self) -> Option<&AccessibilityNode> {
        if let Some(current) = &self.focused_node {
            if let Some(pos) = self.focus_order.iter().position(|id| id == current) {
                if pos + 1 < self.focus_order.len() {
                    let next_id = &self.focus_order[pos + 1];
                    self.focused_node = Some(next_id.clone());
                    return self.get_node(next_id);
                }
            }
        }
        None
    }

    pub fn focus_previous(&mut self) -> Option<&AccessibilityNode> {
        if let Some(current) = &self.focused_node {
            if let Some(pos) = self.focus_order.iter().position(|id| id == current) {
                if pos > 0 {
                    let prev_id = &self.focus_order[pos - 1];
                    self.focused_node = Some(prev_id.clone());
                    return self.get_node(prev_id);
                }
            }
        }
        None
    }

    pub fn build_tree(&self) -> Vec<AccessibilityNode> {
        self.nodes.clone()
    }
}

impl Default for AccessibilityTree {
    fn default() -> Self {
        Self::new()
    }
}

pub trait AriaAttributes {
    fn aria_label(&self) -> Option<&str>;
    fn aria_role(&self) -> Option<&str>;
    fn aria_description(&self) -> Option<&str>;
    fn aria_value(&self) -> Option<&str>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AriaAttributesData {
    pub label: Option<String>,
    pub role: Option<String>,
    pub description: Option<String>,
    pub value: Option<String>,
    pub valuemin: Option<f64>,
    pub valuemax: Option<f64>,
    pub valuenow: Option<f64>,
    pub expanded: Option<bool>,
    pub selected: Option<bool>,
    pub checked: Option<bool>,
    pub disabled: Option<bool>,
    pub hidden: Option<bool>,
    pub required: Option<bool>,
    pub invalid: Option<bool>,
}

impl AriaAttributesData {
    pub fn new() -> Self {
        Self {
            label: None,
            role: None,
            description: None,
            value: None,
            valuemin: None,
            valuemax: None,
            valuenow: None,
            expanded: None,
            selected: None,
            checked: None,
            disabled: None,
            hidden: None,
            required: None,
            invalid: None,
        }
    }
}

pub struct FocusTrap {
    trapped_elements: Vec<String>,
    current_index: usize,
    enabled: bool,
}

impl FocusTrap {
    pub fn new(elements: Vec<String>) -> Self {
        Self {
            trapped_elements: elements,
            current_index: 0,
            enabled: true,
        }
    }

    pub fn handle_tab(&mut self, shift: bool) -> Option<&str> {
        if !self.enabled {
            return None;
        }

        if shift {
            self.current_index = self.current_index.saturating_sub(1);
        } else {
            self.current_index = (self.current_index + 1) % self.trapped_elements.len();
        }

        Some(&self.trapped_elements[self.current_index])
    }

    pub fn disable(&mut self) {
        self.enabled = false;
    }

    pub fn enable(&mut self) {
        self.enabled = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accessibility_node_creation() {
        let node = AccessibilityNode::new("btn-1", Role::Button);
        assert_eq!(node.id, "btn-1");
        assert!(matches!(node.role, Role::Button));
        assert!(!node.disabled);
    }

    #[test]
    fn test_accessibility_node_builder() {
        let node = AccessibilityNode::new("btn-1", Role::Button)
            .label("Click me")
            .description("A clickable button")
            .disabled();

        assert_eq!(node.label, Some("Click me".to_string()));
        assert_eq!(node.description, Some("A clickable button".to_string()));
        assert!(node.disabled);
    }

    #[test]
    fn test_accessibility_node_checked() {
        let node = AccessibilityNode::new("chk-1", Role::CheckBox).checked(true);

        assert_eq!(node.checked, Some(true));
    }

    #[test]
    fn test_accessibility_node_add_child() {
        let mut node = AccessibilityNode::new("parent", Role::Group);
        node.add_child("child-1");
        node.add_child("child-2");

        assert_eq!(node.children.len(), 2);
    }

    #[test]
    fn test_accessibility_tree_creation() {
        let tree = AccessibilityTree::new();
        assert!(tree.nodes.is_empty());
    }

    #[test]
    fn test_accessibility_tree_add_node() {
        let mut tree = AccessibilityTree::new();

        let node = AccessibilityNode::new("btn-1", Role::Button).label("Click");
        tree.add_node(node);

        assert_eq!(tree.nodes.len(), 1);
        assert_eq!(
            tree.get_node("btn-1").unwrap().label,
            Some("Click".to_string())
        );
    }

    #[test]
    fn test_accessibility_tree_focus() {
        let mut tree = AccessibilityTree::new();

        tree.add_node(AccessibilityNode::new("btn-1", Role::Button));

        let mut focused_node = AccessibilityNode::new("btn-2", Role::Button);
        focused_node.focused = true;
        tree.add_node(focused_node);

        let focused = tree.get_focused();
        assert!(focused.is_some());
        assert_eq!(focused.unwrap().id, "btn-2");
    }

    #[test]
    fn test_accessibility_tree_focus_next() {
        let mut tree = AccessibilityTree::new();

        let mut node1 = AccessibilityNode::new("btn-1", Role::Button);
        node1.focused = true;
        tree.add_node(node1);
        tree.add_node(AccessibilityNode::new("btn-2", Role::Button));

        let next = tree.focus_next();
        assert!(next.is_some());
    }

    #[test]
    fn test_focus_trap_tab_forward() {
        let mut trap = FocusTrap::new(vec!["a".to_string(), "b".to_string(), "c".to_string()]);

        let first = trap.handle_tab(false);
        assert_eq!(first, Some("b")); // Starts at index 0, increments to 1

        let second = trap.handle_tab(false);
        assert_eq!(second, Some("c"));
    }

    #[test]
    fn test_focus_trap_tab_backward() {
        let mut trap = FocusTrap::new(vec!["a".to_string(), "b".to_string(), "c".to_string()]);

        // Move forward
        trap.handle_tab(false); // to "b"
        trap.handle_tab(false); // to "c"

        // Then go backward
        let prev = trap.handle_tab(true); // from "c" to "b"
        assert_eq!(prev, Some("b"));
    }

    #[test]
    fn test_aria_attributes_data_creation() {
        let aria = AriaAttributesData::new();
        assert!(aria.label.is_none());
        assert!(aria.role.is_none());
    }

    #[test]
    fn test_focus_trap_creation() {
        let trap = FocusTrap::new(vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        assert!(trap.enabled);
    }

    #[test]
    fn test_focus_trap_disable() {
        let mut trap = FocusTrap::new(vec!["a".to_string(), "b".to_string()]);

        trap.disable();
        let result = trap.handle_tab(false);

        assert!(result.is_none());
    }

    #[test]
    fn test_role_variants() {
        assert!(matches!(Role::Button, Role::Button));
        assert!(matches!(Role::TextInput, Role::TextInput));
        assert!(matches!(Role::CheckBox, Role::CheckBox));
        assert!(matches!(Role::Dialog, Role::Dialog));
    }
}
