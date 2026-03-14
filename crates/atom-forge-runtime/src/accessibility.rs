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
