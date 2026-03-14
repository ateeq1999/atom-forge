//! Developer Tooling - Hot reload and DevTools

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct HotReloader {
    watcher: Option<RecommendedWatcher>,
    receivers: Vec<Receiver<Result<Event, notify::Error>>>,
    watched_paths: Vec<PathBuf>,
    reload_callbacks: Vec<Box<dyn Fn(&Path) + Send + Sync>>,
}

impl HotReloader {
    pub fn new() -> Self {
        Self {
            watcher: None,
            receivers: Vec::new(),
            watched_paths: Vec::new(),
            reload_callbacks: Vec::new(),
        }
    }

    pub fn watch(&mut self, path: impl AsRef<Path>) -> Result<(), String> {
        let path = path.as_ref().to_path_buf();

        let (tx, rx) = channel();

        let mut watcher = RecommendedWatcher::new(
            move |res| {
                tx.send(res).ok();
            },
            Config::default().with_poll_interval(Duration::from_secs(1)),
        )
        .map_err(|e| e.to_string())?;

        watcher
            .watch(&path, RecursiveMode::Recursive)
            .map_err(|e| e.to_string())?;

        self.watcher = Some(watcher);
        self.receivers.push(rx);
        self.watched_paths.push(path);

        Ok(())
    }

    pub fn on_reload(&mut self, callback: impl Fn(&Path) + Send + Sync + 'static) {
        self.reload_callbacks.push(Box::new(callback));
    }

    pub fn poll(&self) -> Vec<PathBuf> {
        let mut changed = Vec::new();

        for rx in &self.receivers {
            while let Ok(Ok(event)) = rx.try_recv() {
                if matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_)) {
                    for path in event.paths {
                        changed.push(path);
                    }
                }
            }
        }

        changed
    }

    pub fn trigger_reload(&self, path: &Path) {
        for callback in &self.reload_callbacks {
            callback(path);
        }
    }
}

impl Default for HotReloader {
    fn default() -> Self {
        Self::new()
    }
}

pub struct DevTools {
    enabled: bool,
    overlay_open: bool,
    store_panel: StorePanel,
    query_panel: QueryPanel,
    performance_panel: PerformancePanel,
}

impl DevTools {
    pub fn new() -> Self {
        Self {
            enabled: false,
            overlay_open: false,
            store_panel: StorePanel::new(),
            query_panel: QueryPanel::new(),
            performance_panel: PerformancePanel::new(),
        }
    }

    pub fn toggle(&mut self) {
        self.overlay_open = !self.overlay_open;
    }

    pub fn is_open(&self) -> bool {
        self.overlay_open
    }

    pub fn store_panel(&mut self) -> &mut StorePanel {
        &mut self.store_panel
    }

    pub fn query_panel(&mut self) -> &mut QueryPanel {
        &mut self.query_panel
    }

    pub fn performance_panel(&mut self) -> &mut PerformancePanel {
        &mut self.performance_panel
    }
}

impl Default for DevTools {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct StorePanel {
    selected_store: Option<String>,
    history: Vec<StoreSnapshot>,
    max_history: usize,
}

impl StorePanel {
    pub fn new() -> Self {
        Self {
            selected_store: None,
            history: Vec::new(),
            max_history: 50,
        }
    }

    pub fn select_store(&mut self, name: &str) {
        self.selected_store = Some(name.to_string());
    }

    pub fn snapshot(&mut self, store_name: &str, state: serde_json::Value) {
        if self.history.len() >= self.max_history {
            self.history.remove(0);
        }

        self.history.push(StoreSnapshot {
            store_name: store_name.to_string(),
            state,
            timestamp: std::time::SystemTime::now(),
        });
    }

    pub fn get_history(&self) -> &[StoreSnapshot] {
        &self.history
    }

    pub fn time_travel(&self, index: usize) -> Option<&StoreSnapshot> {
        self.history.get(index)
    }
}

impl Default for StorePanel {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct StoreSnapshot {
    pub store_name: String,
    pub state: serde_json::Value,
    pub timestamp: std::time::SystemTime,
}

#[derive(Debug, Clone)]
pub struct QueryPanel {
    active_queries: Vec<QueryInfo>,
}

impl QueryPanel {
    pub fn new() -> Self {
        Self {
            active_queries: Vec::new(),
        }
    }

    pub fn register_query(&mut self, name: &str, key: &str) {
        self.active_queries.push(QueryInfo {
            name: name.to_string(),
            key: key.to_string(),
            status: QueryStatus::Loading,
            last_fetched: None,
            cache_ttl: None,
        });
    }

    pub fn update_status(&mut self, key: &str, status: QueryStatus) {
        if let Some(query) = self.active_queries.iter_mut().find(|q| q.key == key) {
            query.status = status.clone();
            if matches!(status, QueryStatus::Success) {
                query.last_fetched = Some(std::time::SystemTime::now());
            }
        }
    }

    pub fn get_queries(&self) -> &[QueryInfo] {
        &self.active_queries
    }
}

impl Default for QueryPanel {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct QueryInfo {
    pub name: String,
    pub key: String,
    pub status: QueryStatus,
    pub last_fetched: Option<std::time::SystemTime>,
    pub cache_ttl: Option<Duration>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum QueryStatus {
    Loading,
    Success,
    Error,
    Stale,
}

#[derive(Debug, Clone)]
pub struct PerformancePanel {
    frame_times: Vec<FrameTime>,
    render_counts: HashMap<String, usize>,
}

#[derive(Debug, Clone)]
pub struct FrameTime {
    pub timestamp: std::time::Instant,
    pub duration_ms: f64,
}

impl PerformancePanel {
    pub fn new() -> Self {
        Self {
            frame_times: Vec::new(),
            render_counts: HashMap::new(),
        }
    }

    pub fn record_frame(&mut self, duration_ms: f64) {
        self.frame_times.push(FrameTime {
            timestamp: std::time::Instant::now(),
            duration_ms,
        });

        if self.frame_times.len() > 1000 {
            self.frame_times.remove(0);
        }
    }

    pub fn record_widget_render(&mut self, widget_name: &str) {
        *self
            .render_counts
            .entry(widget_name.to_string())
            .or_insert(0) += 1;
    }

    pub fn average_frame_time(&self) -> f64 {
        if self.frame_times.is_empty() {
            return 0.0;
        }

        let sum: f64 = self.frame_times.iter().map(|f| f.duration_ms).sum();
        sum / self.frame_times.len() as f64
    }

    pub fn fps(&self) -> f64 {
        let avg = self.average_frame_time();
        if avg > 0.0 {
            1000.0 / avg
        } else {
            0.0
        }
    }

    pub fn get_render_counts(&self) -> &HashMap<String, usize> {
        &self.render_counts
    }
}

impl Default for PerformancePanel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_devtools_creation() {
        let devtools = DevTools::new();
        assert!(!devtools.is_open());
    }

    #[test]
    fn test_devtools_toggle() {
        let mut devtools = DevTools::new();
        assert!(!devtools.is_open());

        devtools.toggle();
        assert!(devtools.is_open());

        devtools.toggle();
        assert!(!devtools.is_open());
    }

    #[test]
    fn test_store_panel_snapshot() {
        let mut panel = StorePanel::new();

        panel.snapshot("counter", serde_json::json!({"count": 42}));

        let history = panel.get_history();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].store_name, "counter");
    }

    #[test]
    fn test_store_panel_time_travel() {
        let mut panel = StorePanel::new();

        panel.snapshot("counter", serde_json::json!({"count": 1}));
        panel.snapshot("counter", serde_json::json!({"count": 2}));
        panel.snapshot("counter", serde_json::json!({"count": 3}));

        let snapshot = panel.time_travel(1).unwrap();
        assert_eq!(snapshot.state["count"], 2);
    }

    #[test]
    fn test_query_panel_register() {
        let mut panel = QueryPanel::new();

        panel.register_query("users", "users-list");

        let queries = panel.get_queries();
        assert_eq!(queries.len(), 1);
        assert_eq!(queries[0].name, "users");
    }

    #[test]
    fn test_query_panel_update_status() {
        let mut panel = QueryPanel::new();

        panel.register_query("users", "users-list");
        panel.update_status("users-list", QueryStatus::Success);

        let queries = panel.get_queries();
        assert_eq!(queries[0].status, QueryStatus::Success);
        assert!(queries[0].last_fetched.is_some());
    }

    #[test]
    fn test_performance_panel_record_frame() {
        let mut panel = PerformancePanel::new();

        panel.record_frame(16.5);
        panel.record_frame(17.2);

        assert_eq!(panel.average_frame_time(), (16.5 + 17.2) / 2.0);
    }

    #[test]
    fn test_performance_panel_fps() {
        let mut panel = PerformancePanel::new();

        panel.record_frame(16.67); // ~60fps

        let fps = panel.fps();
        assert!(fps > 59.0 && fps < 61.0);
    }

    #[test]
    fn test_performance_panel_render_counts() {
        let mut panel = PerformancePanel::new();

        panel.record_widget_render("Button");
        panel.record_widget_render("Button");
        panel.record_widget_render("Text");

        let counts = panel.get_render_counts();
        assert_eq!(counts["Button"], 2);
        assert_eq!(counts["Text"], 1);
    }
}

use std::collections::HashMap;
