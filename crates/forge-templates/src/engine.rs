//! AtomTemplateEngine - Thin wrapper around Atom Engine v5 for Atom Forge

use atom_engine::Atom;
use serde_json::Value;
use std::path::Path;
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
