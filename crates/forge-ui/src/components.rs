//! Forge UI Components

use std::collections::HashMap;

pub struct ComponentRegistry {
    components: HashMap<String, ComponentDef>,
}

struct ComponentDef {
    name: String,
    props: Vec<String>,
}

impl ComponentRegistry {
    pub fn new() -> Self {
        Self {
            components: HashMap::new(),
        }
    }

    pub fn register(&mut self, name: &str, props: Vec<String>) {
        self.components.insert(
            name.to_string(),
            ComponentDef {
                name: name.to_string(),
                props,
            },
        );
    }

    pub fn get(&self, name: &str) -> Option<&ComponentDef> {
        self.components.get(name)
    }

    pub fn list(&self) -> Vec<&str> {
        self.components.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for ComponentRegistry {
    fn default() -> Self {
        Self::new()
    }
}
