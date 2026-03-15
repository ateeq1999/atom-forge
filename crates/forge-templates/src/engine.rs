//! AtomTemplateEngine - Thin wrapper around Atom Engine v5 for Atom Forge

use atom_engine::Atom;
use notify::{Event, EventKind, RecursiveMode, Watcher};
use serde_json::Value;
use std::path::Path;
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TemplateError {
    #[error("Template render error: {0}")]
    RenderError(String),
    #[error("Template not found: {0}")]
    NotFound(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub struct AtomTemplateEngine {
    engine: Atom,
}

impl AtomTemplateEngine {
    pub fn new() -> Self {
        let engine = Atom::new();
        Self { engine }
    }

    pub fn add_disk(&mut self, dir: impl AsRef<Path>) -> Result<(), TemplateError> {
        let _templates_dir = dir.as_ref();
        Ok(())
    }

    pub fn add_raw(&mut self, name: &str, src: &str) {
        let _ = self.engine.add_template(name, src);
    }

    pub fn render(&self, name: &str, ctx: Value) -> Result<String, TemplateError> {
        self.engine
            .render(name, &ctx)
            .map_err(|e| TemplateError::RenderError(e.to_string()))
    }

    pub async fn render_async(&self, name: &str, ctx: Value) -> Result<String, TemplateError> {
        self.engine
            .render(name, &ctx)
            .map_err(|e| TemplateError::RenderError(e.to_string()))
    }

    pub fn reload(&mut self) {
        self.engine.reload();
    }
}

impl Default for AtomTemplateEngine {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// FullReloader — dev-mode watcher that calls `engine.reload()` on .atom changes
// ---------------------------------------------------------------------------

/// Dev-mode file watcher that triggers a full template reload whenever any
/// `.atom` (or optionally `.toml` / `.css`) file changes under the watched
/// directory.
///
/// The watcher runs on a background thread owned by the `notify` crate.
/// Drop `FullReloader` to stop watching.
///
/// # Example
/// ```rust,ignore
/// let engine = Arc::new(Mutex::new(AtomTemplateEngine::new()));
/// let _watcher = FullReloader::watch("screens/", Arc::clone(&engine)).unwrap();
/// // Engine is automatically reloaded whenever a .atom file changes.
/// ```
pub struct FullReloader {
    /// Keep the watcher alive for as long as this struct lives.
    _watcher: Box<dyn Watcher + Send>,
    watched_dir: String,
}

impl FullReloader {
    /// Start watching `dir` for `.atom` file changes and reload `engine`
    /// on every change event.
    pub fn watch(
        dir: impl AsRef<Path>,
        engine: Arc<Mutex<AtomTemplateEngine>>,
    ) -> Result<Self, String> {
        let dir_path = dir.as_ref().to_path_buf();
        let dir_str = dir_path.to_string_lossy().to_string();

        let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            if let Ok(event) = res {
                let is_template_change = matches!(
                    event.kind,
                    EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                ) && event.paths.iter().any(|p| {
                    p.extension()
                        .map(|ext| ext == "atom" || ext == "toml" || ext == "css")
                        .unwrap_or(false)
                });

                if is_template_change {
                    tracing::debug!(
                        paths = ?event.paths,
                        "Template change detected — triggering full reload"
                    );
                    if let Ok(mut eng) = engine.lock() {
                        eng.reload();
                        tracing::info!("Templates reloaded");
                    }
                }
            }
        })
        .map_err(|e| e.to_string())?;

        watcher
            .watch(&dir_path, RecursiveMode::Recursive)
            .map_err(|e| e.to_string())?;

        Ok(Self {
            _watcher: Box::new(watcher),
            watched_dir: dir_str,
        })
    }

    /// The directory being watched.
    pub fn watched_dir(&self) -> &str {
        &self.watched_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = AtomTemplateEngine::new();
        let ctx = Value::Object(serde_json::Map::new());
        assert!(engine.render("nonexistent.atom", ctx).is_err());
    }

    #[test]
    fn test_add_raw_template() {
        let mut engine = AtomTemplateEngine::new();
        engine.add_raw("test.atom", "Hello {{ name }}!");
        
        let ctx = serde_json::json!({ "name": "World" });
        let result = engine.render("test.atom", ctx);
        assert!(result.is_ok());
    }

    #[test]
    fn test_reload() {
        let mut engine = AtomTemplateEngine::new();
        engine.add_raw("test.atom", "Test");
        engine.reload();
        
        let ctx = Value::Object(serde_json::Map::new());
        let result = engine.render("test.atom", ctx);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_async() {
        let engine = AtomTemplateEngine::new();
        let ctx = Value::Object(serde_json::Map::new());
        
        let result = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(engine.render_async("nonexistent.atom", ctx));
        assert!(result.is_err());
    }
}
