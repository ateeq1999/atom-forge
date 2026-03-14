//! Forge Test - Testing infrastructure for Atom Forge

use atom_forge_runtime::widget::WidgetTree;
use atom_forge_runtime::Widget;
use serde_json::Value;
use std::path::PathBuf;

pub struct TestDatabase {
    connection: Option<rusqlite::Connection>,
}

impl TestDatabase {
    pub fn new() -> Self {
        let conn = rusqlite::Connection::open_in_memory().ok();
        Self { connection: conn }
    }

    pub fn migrate(&self) -> Result<(), String> {
        if let Some(conn) = &self.connection {
            conn.execute_batch(
                r#"
                CREATE TABLE IF NOT EXISTS _forge_schema_migrations (
                    version INTEGER PRIMARY KEY,
                    name TEXT NOT NULL,
                    applied_at INTEGER NOT NULL
                );
                "#,
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("No connection".to_string())
        }
    }

    pub fn reset(&self) -> Result<(), String> {
        if let Some(conn) = &self.connection {
            let tables: Vec<String> = conn
                .prepare(
                    "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'",
                )
                .map_err(|e| e.to_string())?
                .query_map([], |row| row.get(0))
                .map_err(|e| e.to_string())?
                .filter_map(|r| r.ok())
                .collect();

            for table in tables {
                conn.execute(&format!("DELETE FROM {}", table), [])
                    .map_err(|e| e.to_string())?;
            }
            Ok(())
        } else {
            Err("No connection".to_string())
        }
    }

    pub fn execute(&self, sql: &str) -> Result<(), String> {
        if let Some(conn) = &self.connection {
            conn.execute_batch(sql).map_err(|e| e.to_string())
        } else {
            Err("No connection".to_string())
        }
    }
}

pub struct TestRuntime {
    pub db: TestDatabase,
    pub widget_assertions_enabled: bool,
}

impl TestRuntime {
    pub fn new() -> Self {
        let db = TestDatabase::new();
        db.migrate().ok();
        Self {
            db,
            widget_assertions_enabled: true,
        }
    }

    pub fn with_database(db: TestDatabase) -> Self {
        Self {
            db,
            widget_assertions_enabled: true,
        }
    }
}

pub fn render_component(path: &str, props: Value) -> WidgetTree {
    WidgetTree::new(Widget::text(format!(
        "Component: {} with props: {:?}",
        path, props
    )))
}

pub fn render_screen(path: &str, loader_data: Option<Value>) -> WidgetTree {
    WidgetTree::new(Widget::text(format!(
        "Screen: {} with data: {:?}",
        path, loader_data
    )))
}

#[macro_export]
macro_rules! assert_widget {
    ($tree:expr, text($text:expr)) => {
        assert!(
            $tree.has_text($text),
            "Expected widget tree to contain text: {}",
            $text
        )
    };
    ($tree:expr, class($class:expr)) => {
        assert!(
            $tree.has_class($class),
            "Expected widget tree to have class: {}",
            $class
        )
    };
    ($tree:expr, widget($widget:pat)) => {
        match &$tree.root {
            $widget => {}
            other => panic!("Expected widget pattern {:?}, got {:?}", $widget, other),
        }
    };
}

#[macro_export]
macro_rules! assert_snapshot {
    ($widget:expr) => {{
        let serialized = serde_json::to_string(&$widget).unwrap();
        let snapshot_name = std::file!().replace("\\", "/").replace(".rs", "");
        let snapshot_dir = std::path::PathBuf::from("tests/snapshots");

        std::fs::create_dir_all(&snapshot_dir).ok();

        let snapshot_file = snapshot_dir.join(format!("{}.snap", snapshot_name));

        if let Ok(existing) = std::fs::read_to_string(&snapshot_file) {
            if existing.trim() != serialized.trim() {
                panic!(
                    "Snapshot mismatch!\nExpected:\n{}\n\nGot:\n{}",
                    existing, serialized
                );
            }
        } else {
            std::fs::write(&snapshot_file, &serialized).ok();
        }
    }};
}

pub trait WidgetAssertions {
    fn has_text(&self, text: &str) -> bool;
    fn has_class(&self, class: &str) -> bool;
    fn count_widgets(&self, widget_type: &str) -> usize;
    fn find_by_id(&self, id: &str) -> Option<&Widget>;
}

impl WidgetAssertions for WidgetTree {
    fn has_text(&self, text: &str) -> bool {
        self.has_text_impl(&self.root, text)
    }

    fn has_class(&self, class: &str) -> bool {
        self.has_class_impl(&self.root, class)
    }

    fn count_widgets(&self, widget_type: &str) -> usize {
        self.count_widgets_impl(&self.root, widget_type)
    }

    fn find_by_id(&self, _id: &str) -> Option<&Widget> {
        None
    }
}

impl WidgetTree {
    fn has_text_impl(&self, widget: &Widget, text: &str) -> bool {
        match widget {
            Widget::Text(t) => t.content.contains(text),
            Widget::HStack(h) | Widget::VStack(h) | Widget::ZStack(h) => {
                h.children.iter().any(|c| self.has_text_impl(c, text))
            }
            _ => false,
        }
    }

    fn has_class_impl(&self, widget: &Widget, class: &str) -> bool {
        match widget {
            Widget::Text(t) => t.class.as_ref().map(|c| c.contains(class)).unwrap_or(false),
            Widget::HStack(h) | Widget::VStack(h) | Widget::ZStack(h) => {
                h.class.as_ref().map(|c| c.contains(class)).unwrap_or(false)
            }
            _ => false,
        }
    }

    fn count_widgets_impl(&self, widget: &Widget, widget_type: &str) -> usize {
        let type_match = match widget {
            Widget::Text(_) => widget_type == "text",
            Widget::HStack(_) => widget_type == "hstack",
            Widget::VStack(_) => widget_type == "vstack",
            Widget::Button(_) => widget_type == "button",
            Widget::Image(_) => widget_type == "image",
            _ => false,
        };

        let children_count = match widget {
            Widget::HStack(h) | Widget::VStack(h) | Widget::ZStack(h) => h
                .children
                .iter()
                .map(|c| self.count_widgets_impl(c, widget_type))
                .sum(),
            _ => 0,
        };

        if type_match {
            children_count + 1
        } else {
            children_count
        }
    }
}

pub struct E2ETestSession {
    app_window: Option<()>,
}

impl E2ETestSession {
    pub fn new() -> Self {
        Self { app_window: None }
    }

    pub fn click(&mut self, _selector: &str) -> Result<(), String> {
        Ok(())
    }

    pub fn type_text(&mut self, _selector: &str, _text: &str) -> Result<(), String> {
        Ok(())
    }

    pub fn wait_for(&mut self, _selector: &str) -> Result<(), String> {
        Ok(())
    }

    pub fn screenshot(&self) -> Result<Vec<u8>, String> {
        Ok(Vec::new())
    }
}

pub struct TestConfig {
    pub snapshot_dir: PathBuf,
    pub enable_screenshots: bool,
    pub headless: bool,
}

impl Default for TestConfig {
    fn default() -> Self {
        Self {
            snapshot_dir: PathBuf::from("tests/snapshots"),
            enable_screenshots: false,
            headless: true,
        }
    }
}
