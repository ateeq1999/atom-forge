//! Forge Router - Route definitions

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteParams {
    pub path: String,
    pub params: std::collections::HashMap<String, String>,
}

impl RouteParams {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.params.get(key).map(|s| s.as_str())
    }
}

pub struct Router {
    routes: Vec<Route>,
}

struct Route {
    pattern: String,
    path: String,
    screen: String,
}

impl Router {
    pub fn new() -> Self {
        Self { routes: Vec::new() }
    }

    pub fn register(&mut self, pattern: &str, screen: &str) {
        self.routes.push(Route {
            pattern: pattern.to_string(),
            path: pattern.to_string(),
            screen: screen.to_string(),
        });
    }

    pub fn match_route(&self, path: &str) -> Option<RouteParams> {
        for route in &self.routes {
            if route.path == path {
                return Some(RouteParams {
                    path: path.to_string(),
                    params: std::collections::HashMap::new(),
                });
            }
        }
        None
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}
