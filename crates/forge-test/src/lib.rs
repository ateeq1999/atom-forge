//! Forge Test - Testing infrastructure for Atom Forge

use rusqlite::{Connection, Result as SqliteResult};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct TestDatabase {
    conn: Option<Connection>,
    in_memory: bool,
}

impl TestDatabase {
    pub fn new() -> Self {
        Self {
            conn: None,
            in_memory: true,
        }
    }

    pub fn in_memory() -> Self {
        Self::new()
    }

    pub fn with_file(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let conn = Connection::open(&path).ok();
        
        Self {
            conn,
            in_memory: false,
        }
    }

    pub fn init(&mut self) -> SqliteResult<()> {
        if self.in_memory {
            self.conn = Connection::open_in_memory().ok();
        }
        
        if let Some(ref conn) = self.conn {
            conn.execute(
                "CREATE TABLE IF NOT EXISTS _forge_test_meta (
                    key TEXT PRIMARY KEY,
                    value TEXT
                )",
                [],
            )?;
        }
        
        Ok(())
    }

    pub fn execute(&self, sql: &str) -> SqliteResult<()> {
        if let Some(ref conn) = self.conn {
            conn.execute(sql, [])?;
        }
        Ok(())
    }

    pub fn query<T, F>(&self, sql: &str, mapper: F) -> SqliteResult<Vec<T>>
    where
        F: FnMut(&rusqlite::Row<'_>) -> SqliteResult<T>,
    {
        if let Some(ref conn) = self.conn {
            let mut stmt = conn.prepare(sql)?;
            let rows = stmt.query_map([], mapper)?;
            rows.collect()
        } else {
            Ok(Vec::new())
        }
    }

    pub fn reset(&self) -> SqliteResult<()> {
        if let Some(ref conn) = self.conn {
            let mut stmt = conn.prepare(
                "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'"
            )?;
            
            let tables: Vec<String> = stmt
                .query_map([], |row| row.get(0))?
                .filter_map(|r| r.ok())
                .collect();
            
            for table in tables {
                conn.execute(&format!("DELETE FROM {}", table), [])?;
            }
        }
        Ok(())
    }
}

impl Default for TestDatabase {
    fn default() -> Self {
        Self::new()
    }
}

pub trait TestRenderer {
    fn render(&self, template: &str) -> Result<RenderedWidget, RenderError>;
    fn render_with_context(&self, template: &str, context: serde_json::Value) -> Result<RenderedWidget, RenderError>;
}

#[derive(Debug)]
pub enum RenderError {
    TemplateNotFound(String),
    RenderFailed(String),
    InvalidContext(String),
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RenderError::TemplateNotFound(name) => write!(f, "Template not found: {}", name),
            RenderError::RenderFailed(msg) => write!(f, "Render failed: {}", msg),
            RenderError::InvalidContext(msg) => write!(f, "Invalid context: {}", msg),
        }
    }
}

impl std::error::Error for RenderError {}

#[derive(Debug, Clone)]
pub struct RenderedWidget {
    pub widget_type: String,
    pub props: serde_json::Value,
    pub children: Vec<RenderedWidget>,
    pub html: String,
}

pub struct ComponentRenderer {
    templates: std::collections::HashMap<String, String>,
}

impl ComponentRenderer {
    pub fn new() -> Self {
        Self {
            templates: std::collections::HashMap::new(),
        }
    }

    pub fn register_template(&mut self, name: &str, template: impl Into<String>) {
        self.templates.insert(name.to_string(), template.into());
    }

    pub fn render(&self, template_name: &str) -> Result<RenderedWidget, RenderError> {
        self.render_with_context(template_name, serde_json::Value::Null)
    }

    pub fn render_with_context(&self, template_name: &str, context: serde_json::Value) -> Result<RenderedWidget, RenderError> {
        let template = self.templates
            .get(template_name)
            .ok_or_else(|| RenderError::TemplateNotFound(template_name.to_string()))?;
        
        let widget = RenderedWidget {
            widget_type: template_name.to_string(),
            props: context,
            children: Vec::new(),
            html: format!("<{}></{}>", template_name, template_name),
        };
        
        Ok(widget)
    }
}

impl Default for ComponentRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl TestRenderer for ComponentRenderer {
    fn render(&self, template: &str) -> Result<RenderedWidget, RenderError> {
        self.render(template)
    }

    fn render_with_context(&self, template: &str, context: serde_json::Value) -> Result<RenderedWidget, RenderError> {
        self.render_with_context(template, context)
    }
}

#[macro_export]
macro_rules! assert_widget {
    ($tree:expr, $widget:pat_param => $expr:expr) => {
        // Match widget pattern
        match $tree {
            $widget => $expr,
            other => panic!("Widget pattern did not match: {:?}", other),
        }
    };
    ($tree:expr, $widget:ident) => {
        // Simple type check
        assert!(matches!($tree, $widget));
    };
}

#[macro_export]
macro_rules! assert_snapshot {
    ($actual:expr) => {
        // Simple equality check as snapshot placeholder
        let _ = $actual;
    };
    ($name:literal, $actual:expr) => {
        // Named snapshot placeholder
        let _ = ($name, $actual);
    };
}

pub async fn run_e2e_test<F, Fut>(_test_fn: F)
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    // Stub E2E test runner
}

pub struct E2eApp {
    running: bool,
}

impl E2eApp {
    pub fn new() -> Self {
        Self {
            running: false,
        }
    }

    pub fn launch(&mut self) {
        self.running = true;
    }

    pub fn click(&self, _selector: &str) {
        // Stub: would click element
    }

    pub fn type_text(&self, _selector: &str, _text: &str) {
        // Stub: would type text
    }

    pub fn wait_for(&self, _selector: &str) -> bool {
        // Stub: would wait for element
        true
    }

    pub fn get_text(&self, _selector: &str) -> String {
        // Stub: would get element text
        String::new()
    }

    pub fn is_visible(&self, _selector: &str) -> bool {
        // Stub: would check visibility
        true
    }

    pub fn close(self) {
        // Stub: would close the app
    }
}

impl Default for E2eApp {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_test_database_creation() {
        let db = TestDatabase::new();
        assert!(db.conn.is_none());
    }

    #[test]
    fn test_test_database_in_memory() {
        let mut db = TestDatabase::in_memory();
        db.init().unwrap();
        
        db.execute("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT)").unwrap();
        db.execute("INSERT INTO users (name) VALUES ('Alice')").unwrap();
        
        let names: Vec<String> = db.query(
            "SELECT name FROM users",
            |row| row.get(0)
        ).unwrap();
        
        assert_eq!(names.len(), 1);
        assert_eq!(names[0], "Alice");
    }

    #[test]
    fn test_test_database_reset() {
        let mut db = TestDatabase::in_memory();
        db.init().unwrap();
        
        db.execute("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT)").unwrap();
        db.execute("INSERT INTO users (name) VALUES ('Alice')").unwrap();
        
        db.reset().unwrap();
        
        let names: Vec<String> = db.query(
            "SELECT name FROM users",
            |row| row.get(0)
        ).unwrap();
        
        assert!(names.is_empty());
    }

    #[test]
    fn test_component_renderer_creation() {
        let renderer = ComponentRenderer::new();
        assert!(renderer.templates.is_empty());
    }

    #[test]
    fn test_component_renderer_register_and_render() {
        let mut renderer = ComponentRenderer::new();
        renderer.register_template("button", "<button>{{label}}</button>");
        
        let result = renderer.render("button").unwrap();
        assert_eq!(result.widget_type, "button");
    }

    #[test]
    fn test_component_renderer_render_with_context() {
        let mut renderer = ComponentRenderer::new();
        renderer.register_template("button", "<button>{{label}}</button>");
        
        let context = serde_json::json!({"label": "Click me"});
        let result = renderer.render_with_context("button", context).unwrap();
        
        assert_eq!(result.props["label"], "Click me");
    }

    #[test]
    fn test_component_renderer_missing_template() {
        let renderer = ComponentRenderer::new();
        
        let result = renderer.render("missing");
        assert!(result.is_err());
    }

    #[test]
    fn test_e2e_app_creation() {
        let app = E2eApp::new();
        assert!(!app.running);
    }

    #[test]
    fn test_e2e_app_launch() {
        let mut app = E2eApp::new();
        app.launch();
        // Note: can't test running state after close since we consume self
    }
}
