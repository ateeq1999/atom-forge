//! Forge UI Components - Component registry and definitions

use std::collections::HashMap;

pub mod data;
pub mod feedback;
pub mod inputs;
pub mod layout;
pub mod navigation;
pub mod overlays;
pub mod typography;

pub use data::*;
pub use feedback::*;
pub use inputs::*;
pub use layout::*;
pub use navigation::*;
pub use overlays::*;
pub use typography::*;

pub struct ComponentRegistry {
    components: HashMap<String, ComponentDef>,
}

struct ComponentDef {
    name: String,
    props: Vec<String>,
    category: ComponentCategory,
}

#[derive(Debug, Clone)]
pub enum ComponentCategory {
    Layout,
    Typography,
    Inputs,
    Feedback,
    Overlays,
    DataDisplay,
    Navigation,
}

impl ComponentRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            components: HashMap::new(),
        };
        registry.register_default_components();
        registry
    }

    fn register_default_components(&mut self) {
        // Layout
        self.register(
            "layout",
            vec!["header", "sidebar", "content", "class"],
            ComponentCategory::Layout,
        );
        self.register("card", vec!["class", "variant"], ComponentCategory::Layout);
        self.register(
            "separator",
            vec!["orientation", "class"],
            ComponentCategory::Layout,
        );
        self.register(
            "scroll-area",
            vec!["class", "scrollbar"],
            ComponentCategory::Layout,
        );

        // Typography
        self.register(
            "heading",
            vec!["level", "class"],
            ComponentCategory::Typography,
        );
        self.register(
            "text",
            vec!["variant", "class"],
            ComponentCategory::Typography,
        );
        self.register(
            "badge",
            vec!["label", "variant", "class"],
            ComponentCategory::Typography,
        );
        self.register(
            "code",
            vec!["code", "inline", "class"],
            ComponentCategory::Typography,
        );

        // Inputs
        self.register(
            "button",
            vec!["label", "variant", "size", "disabled", "class"],
            ComponentCategory::Inputs,
        );
        self.register(
            "input",
            vec!["type", "placeholder", "label", "error", "touched", "class"],
            ComponentCategory::Inputs,
        );
        self.register(
            "textarea",
            vec!["placeholder", "label", "error", "auto_resize", "class"],
            ComponentCategory::Inputs,
        );
        self.register(
            "select",
            vec!["options", "label", "placeholder", "class"],
            ComponentCategory::Inputs,
        );
        self.register(
            "checkbox",
            vec!["label", "checked", "indeterminate", "class"],
            ComponentCategory::Inputs,
        );
        self.register(
            "switch",
            vec!["checked", "disabled", "class"],
            ComponentCategory::Inputs,
        );
        self.register(
            "slider",
            vec!["min", "max", "step", "value", "class"],
            ComponentCategory::Inputs,
        );
        self.register(
            "radio-group",
            vec!["options", "label", "class"],
            ComponentCategory::Inputs,
        );

        // Feedback
        self.register(
            "alert",
            vec!["variant", "class"],
            ComponentCategory::Feedback,
        );
        self.register(
            "toast",
            vec!["title", "description", "variant", "duration", "class"],
            ComponentCategory::Feedback,
        );
        self.register(
            "progress",
            vec!["value", "indeterminate", "class"],
            ComponentCategory::Feedback,
        );
        self.register(
            "spinner",
            vec!["size", "class"],
            ComponentCategory::Feedback,
        );
        self.register(
            "skeleton",
            vec!["width", "height", "variant", "class"],
            ComponentCategory::Feedback,
        );
        self.register(
            "tooltip",
            vec!["content", "side", "class"],
            ComponentCategory::Feedback,
        );

        // Overlays
        self.register(
            "dialog",
            vec!["open", "on_open_change", "class"],
            ComponentCategory::Overlays,
        );
        self.register(
            "sheet",
            vec!["open", "side", "class"],
            ComponentCategory::Overlays,
        );
        self.register(
            "popover",
            vec!["open", "class"],
            ComponentCategory::Overlays,
        );
        self.register(
            "context-menu",
            vec!["items", "class"],
            ComponentCategory::Overlays,
        );
        self.register(
            "dropdown-menu",
            vec!["trigger", "items", "class"],
            ComponentCategory::Overlays,
        );
        self.register(
            "command",
            vec!["placeholder", "class"],
            ComponentCategory::Overlays,
        );

        // Data Display
        self.register(
            "avatar",
            vec!["src", "fallback", "size", "class"],
            ComponentCategory::DataDisplay,
        );
        self.register(
            "data-table",
            vec!["columns", "data", "sortable", "filterable", "class"],
            ComponentCategory::DataDisplay,
        );
        self.register(
            "calendar",
            vec!["selected", "marked_dates", "class"],
            ComponentCategory::DataDisplay,
        );
        self.register(
            "chart",
            vec!["chart_type", "data", "class"],
            ComponentCategory::DataDisplay,
        );
        self.register(
            "tree",
            vec!["nodes", "class"],
            ComponentCategory::DataDisplay,
        );
        self.register(
            "timeline",
            vec!["events", "class"],
            ComponentCategory::DataDisplay,
        );
        self.register(
            "stat",
            vec!["label", "value", "delta", "delta_type", "class"],
            ComponentCategory::DataDisplay,
        );

        // Navigation
        self.register(
            "tabs",
            vec!["tabs", "default_tab", "class"],
            ComponentCategory::Navigation,
        );
        self.register(
            "breadcrumb",
            vec!["items", "class"],
            ComponentCategory::Navigation,
        );
        self.register(
            "pagination",
            vec!["total", "page", "page_size", "class"],
            ComponentCategory::Navigation,
        );
        self.register(
            "sidebar",
            vec!["items", "collapsible", "collapsed", "class"],
            ComponentCategory::Navigation,
        );
        self.register(
            "menubar",
            vec!["items", "class"],
            ComponentCategory::Navigation,
        );
    }

    pub fn register(&mut self, name: &str, props: Vec<String>, category: ComponentCategory) {
        self.components.insert(
            name.to_string(),
            ComponentDef {
                name: name.to_string(),
                props,
                category,
            },
        );
    }

    pub fn get(&self, name: &str) -> Option<&ComponentDef> {
        self.components.get(name)
    }

    pub fn list(&self) -> Vec<&str> {
        self.components.keys().map(|s| s.as_str()).collect()
    }

    pub fn list_by_category(&self, category: ComponentCategory) -> Vec<&str> {
        self.components
            .values()
            .filter(|c| c.category == category)
            .map(|c| c.name.as_str())
            .collect()
    }
}

impl Default for ComponentRegistry {
    fn default() -> Self {
        Self::new()
    }
}
