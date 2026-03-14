//! AtomTemplateEngine - Thin wrapper around Atom Engine v5 for Atom Forge

use atom_engine::prelude::*;
use serde_json::Value;
use std::collections::HashMap;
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
    filters: HashMap<String, FilterFn>,
    functions: HashMap<String, FunctionFn>,
}

type FilterFn = Box<dyn Fn(&Value, &[Value]) -> Result<Value, String> + Send + Sync>;
type FunctionFn = Box<dyn Fn(&[(&str, Value)]) -> Result<Value, String> + Send + Sync>;

impl AtomTemplateEngine {
    pub fn new() -> Self {
        let mut engine = Atom::new();
        engine.full_reload();

        let mut template_engine = Self {
            engine,
            filters: HashMap::new(),
            functions: HashMap::new(),
        };

        template_engine.register_forge_filters();
        template_engine.register_forge_functions();

        template_engine
    }

    pub fn add_disk(&mut self, dir: impl AsRef<Path>) -> Result<(), TemplateError> {
        let templates_dir = dir.as_ref();
        if templates_dir.exists() {
            self.engine.add_disk(templates_dir);
        }
        Ok(())
    }

    pub fn add_raw(&mut self, name: &str, src: &str) {
        self.engine.add_raw(name, src);
    }

    pub fn render(&self, name: &str, ctx: impl Into<Context>) -> Result<String, TemplateError> {
        self.render_with_context(name, ctx.into())
    }

    pub async fn render_async(&self, name: &str, ctx: impl Into<Context> + Send + 'static) -> Result<String, TemplateError> {
        let ctx = ctx.into();
        self.render_with_context(name, ctx)
    }

    fn render_with_context(&self, name: &str, ctx: Context) -> Result<String, TemplateError> {
        self.engine
            .render(name, ctx)
            .map_err(|e| TemplateError::RenderError(e.to_string()))
    }

    pub fn full_reload(&mut self) {
        self.engine.full_reload();
    }

    fn register_forge_filters(&mut self) {
        let currency_filter = Box::new(|value: &Value, _args: &[Value]| -> Result<Value, String> {
            match value {
                Value::Number(n) => {
                    let amount = n.as_f64().unwrap_or(0.0);
                    Ok(Value::String(format!("${:.2}", amount)))
                }
                Value::String(s) => {
                    s.parse::<f64>()
                        .map(|n| Value::String(format!("${:.2}", n)))
                        .map_err(|_| "Invalid number".to_string())
                }
                _ => Err("Expected number or numeric string".to_string()),
            }
        });

        let file_size_filter = Box::new(|value: &Value, _args: &[Value]| -> Result<Value, String> {
            let bytes = match value {
                Value::Number(n) => n.as_u64().unwrap_or(0),
                Value::String(s) => s.parse::<u64>().unwrap_or(0),
                _ => return Err("Expected number".to_string()),
            };

            let units = ["B", "KB", "MB", "GB", "TB"];
            let mut size = bytes as f64;
            let mut unit_idx = 0;

            while size >= 1024.0 && unit_idx < units.len() - 1 {
                size /= 1024.0;
                unit_idx += 1;
            }

            Ok(Value::String(format!("{:.1} {}", size, units[unit_idx])))
        });

        let time_ago_filter = Box::new(|value: &Value, _args: &[Value]| -> Result<Value, String> {
            let secs = match value {
                Value::Number(n) => n.as_i64().unwrap_or(0),
                Value::String(s) => s.parse::<i64>().unwrap_or(0),
                _ => return Err("Expected number".to_string()),
            };

            let interval = chrono::Utc::now().timestamp() - secs;

            let result = if interval < 60 {
                "just now"
            } else if interval < 3600 {
                let mins = interval / 60;
                format!("{} minute{} ago", mins, if mins == 1 { "" } else { "s" })
            } else if interval < 86400 {
                let hours = interval / 3600;
                format!("{} hour{} ago", hours, if hours == 1 { "" } else { "s" })
            } else if interval < 2592000 {
                let days = interval / 86400;
                format!("{} day{} ago", days, if days == 1 { "" } else { "s" })
            } else if interval < 31536000 {
                let months = interval / 2592000;
                format!("{} month{} ago", months, if months == 1 { "" } else { "s" })
            } else {
                let years = interval / 31536000;
                format!("{} year{} ago", years, if years == 1 { "" } else { "s" })
            };

            Ok(Value::String(result.to_string()))
        });

        self.engine.tera.register_filter("currency", currency_filter);
        self.engine.tera.register_filter("file_size", file_size_filter);
        self.engine.tera.register_filter("time_ago", time_ago_filter);
    }

    fn register_forge_functions(&mut self) {
        let navigate_fn = Box::new(|args: &[(&str, Value)]| -> Result<Value, String> {
            let path = args
                .iter()
                .find(|(k, _)| *k == "path")
                .map(|(_, v)| v.as_str().unwrap_or("/"))
                .unwrap_or("/");
            Ok(Value::String(format!("navigate:{}", path)))
        });

        let route_fn = Box::new(|args: &[(&str, Value)]| -> Result<Value, String> {
            let param = args
                .iter()
                .find(|(k, _)| *k == "param")
                .map(|(_, v)| v.as_str().unwrap_or(""))
                .unwrap_or("");
            Ok(Value::String(format!("route_param:{}", param)))
        });

        let store_fn = Box::new(|args: &[(&str, Value)]| -> Result<Value, String> {
            let name = args
                .iter()
                .find(|(k, _)| *k == "name")
                .map(|(_, v)| v.as_str().unwrap_or(""))
                .unwrap_or("");
            Ok(Value::String(format!("store:{}", name)))
        });

        self.engine.tera.register_function("navigate", navigate_fn);
        self.engine.tera.register_function("route", route_fn);
        self.engine.tera.register_function("store", store_fn);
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
    fn test_currency_filter() {
        let engine = AtomTemplateEngine::new();
        engine.add_raw("test_currency.atom", "{{ 1234.56 | currency }}");
        
        let result = engine.render("test_currency.atom", Context::new());
        assert!(result.is_ok());
    }

    #[test]
    fn test_file_size_filter() {
        let engine = AtomTemplateEngine::new();
        engine.add_raw("test_size.atom", "{{ 1024 | file_size }}");
        
        let result = engine.render("test_size.atom", Context::new());
        assert!(result.is_ok());
    }
}
