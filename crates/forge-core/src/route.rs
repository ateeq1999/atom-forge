//! Route-related types shared across the router and runtime.

use std::collections::HashMap;

/// Parameters extracted from a dynamic route segment.
///
/// For a route `/users/$id`, navigating to `/users/42` produces
/// `RouteParams { params: { "id" → "42" } }`.
#[derive(Debug, Clone, Default)]
pub struct RouteParams {
    pub params: HashMap<String, String>,
    pub path: String,
}

impl RouteParams {
    pub fn new(path: impl Into<String>) -> Self {
        Self { params: HashMap::new(), path: path.into() }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.params.get(key).map(|s| s.as_str())
    }
}

/// Return value from a `#[forge_guard]` navigation guard function.
#[derive(Debug, Clone)]
pub enum GuardResult {
    /// Allow navigation to proceed.
    Allow,
    /// Redirect to a different path before rendering.
    Redirect(String),
    /// Block navigation entirely (shows an error or stays on current screen).
    Deny,
}
