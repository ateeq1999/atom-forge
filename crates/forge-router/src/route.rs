//! Forge Router - File-based routing with TanStack Start conventions

use notify::{Event, EventKind, RecursiveMode, Watcher};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteParams {
    pub path: String,
    pub params: HashMap<String, String>,
    pub query: HashMap<String, String>,
}

impl RouteParams {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.params.get(key).map(|s| s.as_str())
    }

    pub fn query(&self, key: &str) -> Option<&str> {
        self.query.get(key).map(|s| s.as_str())
    }
}

struct Route {
    pattern: Regex,
    path: String,
    screen: String,
    route_type: RouteType,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)]
enum RouteType {
    Static,
    Dynamic,
    CatchAll,
    Layout,
    Root,
}

pub struct Router {
    routes: Vec<Route>,
    layouts: Vec<Route>,
    history: Vec<HistoryEntry>,
    history_index: usize,
}

#[derive(Debug, Clone)]
struct HistoryEntry {
    path: String,
    params: HashMap<String, String>,
}

impl Router {
    pub fn new() -> Self {
        Self {
            routes: Vec::new(),
            layouts: Vec::new(),
            history: Vec::new(),
            history_index: 0,
        }
    }

    pub fn scan_screens(&mut self, screens_dir: &Path) -> Result<(), std::io::Error> {
        if !screens_dir.exists() {
            return Ok(());
        }

        self.scan_dir(screens_dir, screens_dir)
    }

    fn scan_dir(&mut self, dir: &Path, base: &Path) -> Result<(), std::io::Error> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                self.scan_dir(&path, base)?;
            } else if let Some(ext) = path.extension() {
                if ext == "atom" {
                    if let Some(relative) = path.strip_prefix(base).ok() {
                        let route_path = self.filename_to_route(relative);
                        let screen = path.to_string_lossy().to_string();
                        self.register(&route_path, &screen);
                    }
                }
            }
        }
        Ok(())
    }

    fn filename_to_route(&self, relative: &Path) -> String {
        let mut components: Vec<String> = Vec::new();

        for part in relative.parent().map(|p| p.iter()).into_iter().flatten() {
            if let Some(s) = part.to_str() {
                if !s.is_empty() && s != "screens" {
                    components.push(s.to_string());
                }
            }
        }

        let filename = relative
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("index");

        match filename {
            "index" => {
                if components.is_empty() {
                    "/".to_string()
                } else {
                    format!("/{}", components.join("/"))
                }
            }
            "__root" => "/".to_string(),
            "__layout" => {
                if components.is_empty() {
                    "/".to_string()
                } else {
                    format!("/{}", components.join("/"))
                }
            }
            name if name.starts_with('$') => {
                let param_name = &name[1..];
                if components.is_empty() {
                    format!("/:{}", param_name)
                } else {
                    format!("/{}/:{}", components.join("/"), param_name)
                }
            }
            name if name.starts_with("[...") => {
                let param_name = name.trim_start_matches("[...").trim_end_matches(']');
                if components.is_empty() {
                    format!("/:{}...", param_name)
                } else {
                    format!("/{}/:{}...", components.join("/"), param_name)
                }
            }
            _ => {
                if components.is_empty() {
                    format!("/{}", filename)
                } else {
                    format!("/{}/{}", components.join("/"), filename)
                }
            }
        }
    }

    pub fn register(&mut self, pattern: &str, screen: &str) {
        let route_type = if pattern.contains("$") {
            RouteType::Dynamic
        } else if pattern.contains("[...") {
            RouteType::CatchAll
        } else if pattern.starts_with("__") {
            RouteType::Layout
        } else {
            RouteType::Static
        };

        let regex_pattern = self.pattern_to_regex(pattern);

        let route = Route {
            pattern: Regex::new(&regex_pattern).unwrap(),
            path: pattern.to_string(),
            screen: screen.to_string(),
            route_type: route_type.clone(),
        };

        if route_type == RouteType::Layout || pattern.contains("__layout") {
            self.layouts.push(route);
        } else {
            self.routes.push(route);
        }
    }

    fn pattern_to_regex(&self, pattern: &str) -> String {
        let mut regex = String::from("^");

        let mut chars = pattern.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '/' => regex.push_str("/"),
                '$' => {
                    let mut param_name = String::new();
                    while let Some(&next) = chars.peek() {
                        if next.is_alphanumeric() || next == '_' {
                            param_name.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    regex.push_str(&format!(r"(?P<{}>[^/]+)", param_name));
                }
                '.' => regex.push_str("\\."),
                '*' => regex.push_str(".*"),
                '[' => {
                    regex.push_str("(");
                }
                ']' => {
                    regex.push_str(")?");
                }
                _ => {
                    if c.is_alphanumeric() || c == '-' || c == '_' {
                        regex.push(c);
                    }
                }
            }
        }

        regex.push('$');
        regex
    }

    pub fn match_route(&self, path: &str) -> Option<RouteMatch> {
        for route in &self.routes {
            if let Some(captures) = route.pattern.captures(path) {
                let mut params = HashMap::new();

                for name in route.pattern.capture_names() {
                    if let Some(name) = name {
                        if let Some(value) = captures.name(name) {
                            params.insert(name.to_string(), value.as_str().to_string());
                        }
                    }
                }

                return Some(RouteMatch {
                    path: path.to_string(),
                    params: RouteParams {
                        path: path.to_string(),
                        params,
                        query: HashMap::new(),
                    },
                    screen: route.screen.clone(),
                });
            }
        }
        None
    }

    pub fn navigate(&mut self, path: &str, params: HashMap<String, String>) {
        if let Some(current) = self.history.get(self.history_index) {
            if current.path == path && current.params == params {
                return;
            }
        }

        self.history.truncate(self.history_index + 1);
        self.history.push(HistoryEntry {
            path: path.to_string(),
            params,
        });
        self.history_index = self.history.len() - 1;
    }

    pub fn navigate_back(&mut self) -> Option<&HistoryEntry> {
        if self.history_index > 0 {
            self.history_index -= 1;
            self.history.get(self.history_index)
        } else {
            None
        }
    }

    pub fn navigate_forward(&mut self) -> Option<&HistoryEntry> {
        if self.history_index < self.history.len() - 1 {
            self.history_index += 1;
            self.history.get(self.history_index)
        } else {
            None
        }
    }

    pub fn can_go_back(&self) -> bool {
        self.history_index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_index < self.history.len() - 1
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// NavigateDirective — shareable handle for @navigate(path) in templates/code
// ─────────────────────────────────────────────────────────────────────────────

/// A cloneable handle that lets any part of the app trigger programmatic navigation.
///
/// ```rust,ignore
/// let nav = NavigateDirective::new(router.clone());
/// nav.navigate("/settings");
/// nav.replace("/login");
/// nav.back();
/// nav.forward();
/// ```
#[derive(Clone)]
pub struct NavigateDirective {
    router: Arc<Mutex<Router>>,
}

impl NavigateDirective {
    pub fn new(router: Arc<Mutex<Router>>) -> Self {
        Self { router }
    }

    /// Push `path` onto the history stack (equivalent to `@navigate(path)`).
    pub fn navigate(&self, path: &str) {
        self.router.lock().unwrap().navigate(path, HashMap::new());
    }

    /// Push `path` with query parameters.
    pub fn navigate_with_params(&self, path: &str, params: HashMap<String, String>) {
        self.router.lock().unwrap().navigate(path, params);
    }

    /// Replace current history entry with `path` (no new entry pushed).
    pub fn replace(&self, path: &str) {
        let mut r = self.router.lock().unwrap();
        // Truncate forward history then overwrite current entry.
        if r.history_index < r.history.len() {
            r.history[r.history_index] = HistoryEntry {
                path: path.to_string(),
                params: HashMap::new(),
            };
        } else {
            r.history.push(HistoryEntry {
                path: path.to_string(),
                params: HashMap::new(),
            });
            r.history_index = r.history.len() - 1;
        }
    }

    /// Navigate back in history (equivalent to `@navigate.back()`).
    pub fn back(&self) {
        self.router.lock().unwrap().navigate_back();
    }

    /// Navigate forward in history (equivalent to `@navigate.forward()`).
    pub fn forward(&self) {
        self.router.lock().unwrap().navigate_forward();
    }

    /// Current path of the active history entry.
    pub fn current_path(&self) -> String {
        let r = self.router.lock().unwrap();
        r.history
            .get(r.history_index)
            .map(|e| e.path.clone())
            .unwrap_or_else(|| "/".to_string())
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ScreensWatcher — dev-mode file watcher for the screens/ directory
// ─────────────────────────────────────────────────────────────────────────────

/// Callback type for screen change events.
pub type ScreenChangeCallback = Arc<dyn Fn(ScreenChangeEvent) + Send + Sync>;

#[derive(Debug, Clone)]
pub struct ScreenChangeEvent {
    /// The file that changed.
    pub path: PathBuf,
    pub kind: ScreenChangeKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScreenChangeKind {
    Created,
    Modified,
    Removed,
}

/// Watches a `screens/` directory and invokes callbacks when `.atom` files
/// are created, modified, or removed.  Designed for dev-mode hot-reload.
pub struct ScreensWatcher {
    _watcher: Box<dyn Watcher + Send>,
    screens_dir: PathBuf,
}

impl ScreensWatcher {
    /// Start watching `screens_dir`.  `on_change` is called on every relevant event.
    pub fn new(
        screens_dir: impl Into<PathBuf>,
        on_change: ScreenChangeCallback,
    ) -> Result<Self, notify::Error> {
        let screens_dir = screens_dir.into();
        let screens_dir_clone = screens_dir.clone();

        let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            if let Ok(event) = res {
                let kind = match event.kind {
                    EventKind::Create(_) => ScreenChangeKind::Created,
                    EventKind::Modify(_) => ScreenChangeKind::Modified,
                    EventKind::Remove(_) => ScreenChangeKind::Removed,
                    _ => return,
                };

                for path in event.paths {
                    if path.extension().map(|e| e == "atom").unwrap_or(false) {
                        on_change(ScreenChangeEvent {
                            path: path.clone(),
                            kind: kind.clone(),
                        });
                    }
                }
            }
        })?;

        watcher.watch(&screens_dir_clone, RecursiveMode::Recursive)?;

        Ok(Self {
            _watcher: Box::new(watcher),
            screens_dir,
        })
    }

    pub fn screens_dir(&self) -> &Path {
        &self.screens_dir
    }
}

/// Convenience: create a watcher that keeps the router in sync with the filesystem.
pub fn watch_and_sync(
    screens_dir: impl Into<PathBuf>,
    router: Arc<Mutex<Router>>,
) -> Result<ScreensWatcher, notify::Error> {
    let dir = screens_dir.into();
    let dir_clone = dir.clone();

    ScreensWatcher::new(dir, Arc::new(move |event: ScreenChangeEvent| {
        let mut r = router.lock().unwrap();
        match event.kind {
            ScreenChangeKind::Created | ScreenChangeKind::Modified => {
                // Re-scan to pick up the new/changed screen.
                let _ = r.scan_screens(&dir_clone);
            }
            ScreenChangeKind::Removed => {
                // Remove routes whose screen path matches.
                let path_str = event.path.to_string_lossy().to_string();
                r.routes.retain(|rt| rt.screen != path_str);
                r.layouts.retain(|rt| rt.screen != path_str);
            }
        }
    }))
}

#[derive(Debug, Clone)]
pub struct RouteMatch {
    pub path: String,
    pub params: RouteParams,
    pub screen: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_route_params() {
        let mut params = HashMap::new();
        params.insert("id".to_string(), "42".to_string());

        let route_params = RouteParams {
            path: "/users/42".to_string(),
            params,
            query: HashMap::new(),
        };

        assert_eq!(route_params.get("id"), Some("42"));
        assert_eq!(route_params.get("missing"), None);
    }

    #[test]
    fn test_route_params_with_query() {
        let mut params = HashMap::new();
        params.insert("id".to_string(), "42".to_string());

        let mut query = HashMap::new();
        query.insert("sort".to_string(), "name".to_string());

        let route_params = RouteParams {
            path: "/users/42".to_string(),
            params,
            query,
        };

        assert_eq!(route_params.query("sort"), Some("name"));
        assert_eq!(route_params.query("page"), None);
    }

    #[test]
    fn test_router_creation() {
        let router = Router::new();
        assert!(router.routes.is_empty());
        assert!(router.layouts.is_empty());
    }

    #[test]
    fn test_register_route() {
        let mut router = Router::new();
        router.register("/users", "screens/users.atom");
        router.register("/users/$id", "screens/users/[id].atom");

        assert_eq!(router.routes.len(), 2);
    }

    #[test]
    fn test_route_matching() {
        let mut router = Router::new();
        router.register("/users", "screens/users.atom");
        router.register("/users/$id", "screens/users/[id].atom");

        let match_result = router.match_route("/users/42");
        assert!(match_result.is_some());

        let matched = match_result.unwrap();
        let id_value = matched.params.get("id");
        assert!(id_value.is_some());
    }

    #[test]
    fn test_route_matching_no_match() {
        let router = Router::new();

        let match_result = router.match_route("/nonexistent");
        assert!(match_result.is_none());
    }

    #[test]
    fn test_can_go_back_forward() {
        let mut router = Router::new();
        router.navigate("/page1", HashMap::new());
        router.navigate("/page2", HashMap::new());
        router.navigate("/page3", HashMap::new());

        assert!(router.can_go_back());
        assert!(!router.can_go_forward());

        router.navigate_back();
        assert!(router.can_go_back());
        assert!(router.can_go_forward());

        router.navigate_forward();
        assert!(router.can_go_back());
        assert!(!router.can_go_forward());
    }

    #[test]
    fn test_navigation_prevents_duplicates() {
        let mut router = Router::new();
        router.navigate("/page1", HashMap::new());
        router.navigate("/page2", HashMap::new());

        // Navigate back to page1 (current position is 1, so this should work)
        router.navigate_back();

        // Now navigate to page1 again - should prevent since current is /page1
        router.navigate("/page1", HashMap::new());

        assert_eq!(router.history.len(), 2);
    }

    #[test]
    fn test_filename_to_route_index() {
        let router = Router::new();
        let path = Path::new("screens/index.atom");
        let route = router.filename_to_route(path);
        assert_eq!(route, "/");
    }

    #[test]
    fn test_filename_to_route_dynamic() {
        let router = Router::new();
        let path = Path::new("screens/users/$id.atom");
        let route = router.filename_to_route(path);
        assert_eq!(route, "/users/:id");
    }

    #[test]
    fn test_filename_to_route_catch_all() {
        let router = Router::new();
        let path = Path::new("screens/docs/[...slug].atom");
        let route = router.filename_to_route(path);
        assert_eq!(route, "/docs/:slug...");
    }
}
