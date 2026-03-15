//! Developer Tooling - Hot reload and DevTools

use forge_core::QueryStatus;
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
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

// ─────────────────────────────────────────────────────────────────────────────
// Typed hot-reload actions based on which file changed
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotReloadAction {
    /// A `.atom` template changed — re-parse and re-render affected screens.
    TemplateChanged { path: PathBuf },
    /// A `.rs` source file changed — run `cargo check`, recompile if clean.
    SourceChanged { path: PathBuf },
    /// `forge.toml` changed — reload theme tokens and app config.
    ConfigChanged,
    /// Any other file changed (assets, i18n, etc.).
    AssetChanged { path: PathBuf },
}

impl HotReloadAction {
    fn from_path(path: &Path) -> Self {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

        if name == "forge.toml" {
            HotReloadAction::ConfigChanged
        } else if ext == "atom" {
            HotReloadAction::TemplateChanged {
                path: path.to_path_buf(),
            }
        } else if ext == "rs" {
            HotReloadAction::SourceChanged {
                path: path.to_path_buf(),
            }
        } else {
            HotReloadAction::AssetChanged {
                path: path.to_path_buf(),
            }
        }
    }
}

pub type TypedReloadCallback = Arc<dyn Fn(HotReloadAction) + Send + Sync>;

/// Extended hot-reloader that dispatches typed actions.
pub struct TypedHotReloader {
    inner: HotReloader,
    callbacks: Vec<TypedReloadCallback>,
}

impl TypedHotReloader {
    pub fn new() -> Self {
        Self {
            inner: HotReloader::new(),
            callbacks: Vec::new(),
        }
    }

    /// Watch a directory or file.
    pub fn watch(&mut self, path: impl AsRef<Path>) -> Result<(), String> {
        self.inner.watch(path)
    }

    /// Convenience: watch all standard Forge project directories.
    ///
    /// Watches `screens/`, `components/`, `src/`, and `forge.toml` in one call.
    pub fn watch_project(&mut self, project_root: impl AsRef<Path>) -> Result<(), String> {
        let root = project_root.as_ref();

        for dir in &["screens", "components", "src"] {
            let p = root.join(dir);
            if p.exists() {
                self.inner.watch(&p)?;
            }
        }

        let config = root.join("forge.toml");
        if config.exists() {
            self.inner.watch(config)?;
        }

        Ok(())
    }

    /// Register a callback that receives typed reload actions.
    pub fn on_action(&mut self, cb: impl Fn(HotReloadAction) + Send + Sync + 'static) {
        self.callbacks.push(Arc::new(cb));
    }

    /// Poll for pending file events and dispatch typed callbacks.
    /// Call this in a loop (e.g., once per frame in dev mode).
    pub fn tick(&self) {
        for path in self.inner.poll() {
            let action = HotReloadAction::from_path(&path);
            for cb in &self.callbacks {
                cb(action.clone());
            }
        }
    }

    /// Start a background `tokio` task that polls every `interval`.
    /// Returns a `tokio::task::JoinHandle` that the caller can cancel.
    pub fn start_background(
        self,
        interval: Duration,
    ) -> (Arc<Mutex<Self>>, tokio::task::JoinHandle<()>) {
        let shared = Arc::new(Mutex::new(self));
        let shared_clone = shared.clone();

        let handle = tokio::spawn(async move {
            loop {
                {
                    let reloader = shared_clone.lock().unwrap();
                    reloader.tick();
                }
                tokio::time::sleep(interval).await;
            }
        });

        (shared, handle)
    }
}

impl Default for TypedHotReloader {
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
    widget_inspector: WidgetInspector,
    animation_panel: AnimationPanel,
}

impl DevTools {
    pub fn new() -> Self {
        Self {
            enabled: false,
            overlay_open: false,
            store_panel: StorePanel::new(),
            query_panel: QueryPanel::new(),
            performance_panel: PerformancePanel::new(),
            widget_inspector: WidgetInspector::new(),
            animation_panel: AnimationPanel::new(),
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

    pub fn widget_inspector(&mut self) -> &mut WidgetInspector {
        &mut self.widget_inspector
    }

    pub fn animation_panel(&mut self) -> &mut AnimationPanel {
        &mut self.animation_panel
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

#[derive(Debug, Clone)]
pub struct WidgetInspector {
    selected_widget: Option<WidgetInfo>,
    hovered_widget: Option<WidgetInfo>,
    widget_tree: Vec<WidgetInfo>,
}

#[derive(Debug, Clone)]
pub struct WidgetInfo {
    pub id: String,
    pub widget_type: String,
    pub props: HashMap<String, serde_json::Value>,
    pub class: Vec<String>,
    pub position: WidgetPosition,
    pub size: WidgetSize,
    pub children: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct WidgetPosition {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct WidgetSize {
    pub width: f32,
    pub height: f32,
}

impl WidgetInspector {
    pub fn new() -> Self {
        Self {
            selected_widget: None,
            hovered_widget: None,
            widget_tree: Vec::new(),
        }
    }

    pub fn set_widget_tree(&mut self, widgets: Vec<WidgetInfo>) {
        self.widget_tree = widgets;
    }

    pub fn select_widget(&mut self, id: &str) {
        self.selected_widget = self.widget_tree.iter().find(|w| w.id == id).cloned();
    }

    pub fn hover_widget(&mut self, id: &str) {
        self.hovered_widget = self.widget_tree.iter().find(|w| w.id == id).cloned();
    }

    pub fn clear_hover(&mut self) {
        self.hovered_widget = None;
    }

    pub fn get_selected(&self) -> Option<&WidgetInfo> {
        self.selected_widget.as_ref()
    }

    pub fn get_hovered(&self) -> Option<&WidgetInfo> {
        self.hovered_widget.as_ref()
    }

    pub fn get_all_widgets(&self) -> &[WidgetInfo] {
        &self.widget_tree
    }
}

impl Default for WidgetInspector {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct AnimationPanel {
    active_animations: Vec<AnimationInfo>,
    history: Vec<AnimationInfo>,
}

#[derive(Debug, Clone)]
pub struct AnimationInfo {
    pub id: String,
    pub widget_id: String,
    pub property: String,
    pub from_value: f32,
    pub to_value: f32,
    pub current_value: f32,
    pub duration_ms: u64,
    pub easing: String,
    pub progress: f32,
    pub status: AnimationStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnimationStatus {
    Running,
    Paused,
    Completed,
    Cancelled,
}

impl AnimationPanel {
    pub fn new() -> Self {
        Self {
            active_animations: Vec::new(),
            history: Vec::new(),
        }
    }

    pub fn start_animation(&mut self, info: AnimationInfo) {
        self.active_animations.push(info);
    }

    pub fn update_progress(&mut self, id: &str, progress: f32, current_value: f32) {
        if let Some(anim) = self.active_animations.iter_mut().find(|a| a.id == id) {
            anim.progress = progress;
            anim.current_value = current_value;
        }
    }

    pub fn pause_animation(&mut self, id: &str) {
        if let Some(anim) = self.active_animations.iter_mut().find(|a| a.id == id) {
            anim.status = AnimationStatus::Paused;
        }
    }

    pub fn resume_animation(&mut self, id: &str) {
        if let Some(anim) = self.active_animations.iter_mut().find(|a| a.id == id) {
            anim.status = AnimationStatus::Running;
        }
    }

    pub fn cancel_animation(&mut self, id: &str) {
        if let Some(pos) = self.active_animations.iter().position(|a| a.id == id) {
            let mut anim = self.active_animations.remove(pos);
            anim.status = AnimationStatus::Cancelled;
            self.history.push(anim);
        }
    }

    pub fn get_active_animations(&self) -> &[AnimationInfo] {
        &self.active_animations
    }

    pub fn get_history(&self) -> &[AnimationInfo] {
        &self.history
    }

    pub fn clear_completed(&mut self) {
        self.active_animations
            .retain(|a| a.status != AnimationStatus::Completed);
    }
}

impl Default for AnimationPanel {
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

    #[test]
    fn test_widget_inspector_creation() {
        let inspector = WidgetInspector::new();
        assert!(inspector.get_selected().is_none());
        assert!(inspector.get_hovered().is_none());
    }

    #[test]
    fn test_widget_inspector_select_widget() {
        let mut inspector = WidgetInspector::new();

        let widgets = vec![WidgetInfo {
            id: "btn-1".to_string(),
            widget_type: "Button".to_string(),
            props: HashMap::new(),
            class: vec!["primary".to_string()],
            position: WidgetPosition { x: 0.0, y: 0.0 },
            size: WidgetSize {
                width: 100.0,
                height: 40.0,
            },
            children: vec![],
        }];

        inspector.set_widget_tree(widgets);
        inspector.select_widget("btn-1");

        let selected = inspector.get_selected().unwrap();
        assert_eq!(selected.id, "btn-1");
        assert_eq!(selected.widget_type, "Button");
    }

    #[test]
    fn test_widget_inspector_hover_widget() {
        let mut inspector = WidgetInspector::new();

        let widgets = vec![WidgetInfo {
            id: "text-1".to_string(),
            widget_type: "Text".to_string(),
            props: HashMap::new(),
            class: vec![],
            position: WidgetPosition { x: 10.0, y: 20.0 },
            size: WidgetSize {
                width: 50.0,
                height: 20.0,
            },
            children: vec![],
        }];

        inspector.set_widget_tree(widgets);
        inspector.hover_widget("text-1");

        let hovered = inspector.get_hovered().unwrap();
        assert_eq!(hovered.id, "text-1");
        assert_eq!(hovered.position.x, 10.0);
    }

    #[test]
    fn test_widget_inspector_clear_hover() {
        let mut inspector = WidgetInspector::new();

        let widgets = vec![WidgetInfo {
            id: "text-1".to_string(),
            widget_type: "Text".to_string(),
            props: HashMap::new(),
            class: vec![],
            position: WidgetPosition { x: 0.0, y: 0.0 },
            size: WidgetSize {
                width: 10.0,
                height: 10.0,
            },
            children: vec![],
        }];

        inspector.set_widget_tree(widgets);
        inspector.hover_widget("text-1");
        inspector.clear_hover();

        assert!(inspector.get_hovered().is_none());
    }

    #[test]
    fn test_animation_panel_creation() {
        let panel = AnimationPanel::new();
        assert!(panel.get_active_animations().is_empty());
        assert!(panel.get_history().is_empty());
    }

    #[test]
    fn test_animation_panel_start() {
        let mut panel = AnimationPanel::new();

        let info = AnimationInfo {
            id: "anim-1".to_string(),
            widget_id: "btn-1".to_string(),
            property: "opacity".to_string(),
            from_value: 0.0,
            to_value: 1.0,
            current_value: 0.0,
            duration_ms: 300,
            easing: "ease-out".to_string(),
            progress: 0.0,
            status: AnimationStatus::Running,
        };

        panel.start_animation(info);

        assert_eq!(panel.get_active_animations().len(), 1);
    }

    #[test]
    fn test_animation_panel_update_progress() {
        let mut panel = AnimationPanel::new();

        let info = AnimationInfo {
            id: "anim-1".to_string(),
            widget_id: "btn-1".to_string(),
            property: "scale".to_string(),
            from_value: 1.0,
            to_value: 1.5,
            current_value: 1.0,
            duration_ms: 200,
            easing: "ease-in-out".to_string(),
            progress: 0.0,
            status: AnimationStatus::Running,
        };

        panel.start_animation(info);
        panel.update_progress("anim-1", 0.5, 1.25);

        let anim = &panel.get_active_animations()[0];
        assert_eq!(anim.progress, 0.5);
        assert_eq!(anim.current_value, 1.25);
    }

    #[test]
    fn test_animation_panel_pause_resume() {
        let mut panel = AnimationPanel::new();

        let info = AnimationInfo {
            id: "anim-1".to_string(),
            widget_id: "btn-1".to_string(),
            property: "opacity".to_string(),
            from_value: 0.0,
            to_value: 1.0,
            current_value: 0.5,
            duration_ms: 300,
            easing: "linear".to_string(),
            progress: 0.5,
            status: AnimationStatus::Running,
        };

        panel.start_animation(info);
        panel.pause_animation("anim-1");

        assert_eq!(
            panel.get_active_animations()[0].status,
            AnimationStatus::Paused
        );

        panel.resume_animation("anim-1");
        assert_eq!(
            panel.get_active_animations()[0].status,
            AnimationStatus::Running
        );
    }

    #[test]
    fn test_animation_panel_cancel() {
        let mut panel = AnimationPanel::new();

        let info = AnimationInfo {
            id: "anim-1".to_string(),
            widget_id: "btn-1".to_string(),
            property: "opacity".to_string(),
            from_value: 0.0,
            to_value: 1.0,
            current_value: 0.3,
            duration_ms: 300,
            easing: "ease-out".to_string(),
            progress: 0.3,
            status: AnimationStatus::Running,
        };

        panel.start_animation(info);
        panel.cancel_animation("anim-1");

        assert!(panel.get_active_animations().is_empty());
        assert_eq!(panel.get_history()[0].status, AnimationStatus::Cancelled);
    }

    #[test]
    fn test_animation_panel_clear_completed() {
        let mut panel = AnimationPanel::new();

        let mut info = AnimationInfo {
            id: "anim-1".to_string(),
            widget_id: "btn-1".to_string(),
            property: "opacity".to_string(),
            from_value: 0.0,
            to_value: 1.0,
            current_value: 1.0,
            duration_ms: 300,
            easing: "ease-out".to_string(),
            progress: 1.0,
            status: AnimationStatus::Running,
        };
        info.status = AnimationStatus::Completed;

        panel.active_animations.push(info);

        panel.clear_completed();

        assert!(panel.get_active_animations().is_empty());
    }
}
