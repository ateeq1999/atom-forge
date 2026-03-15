//! Drag and Drop support

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DragEvent {
    pub data: serde_json::Value,
    pub kind: DragKind,
    pub source_id: String,
    pub position: Position,
    pub drop_effect: Option<DropEffect>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DragKind {
    Internal,
    External,
    File,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum DropEffect {
    Copy,
    Move,
    Link,
    None,
}

pub struct Draggable {
    pub data: serde_json::Value,
    pub kind: String,
    pub drag_image: Option<String>,
    pub allowed_effects: Vec<DropEffect>,
}

impl Draggable {
    pub fn new(data: serde_json::Value) -> Self {
        Self {
            data,
            kind: "default".to_string(),
            drag_image: None,
            allowed_effects: vec![DropEffect::Copy, DropEffect::Move],
        }
    }

    pub fn kind(mut self, kind: &str) -> Self {
        self.kind = kind.to_string();
        self
    }

    pub fn drag_image(mut self, image_path: &str) -> Self {
        self.drag_image = Some(image_path.to_string());
        self
    }

    pub fn allowed_effects(mut self, effects: Vec<DropEffect>) -> Self {
        self.allowed_effects = effects;
        self
    }
}

pub struct Droppable {
    pub accepts: Vec<String>,
    pub on_drop: Option<Box<dyn Fn(DragEvent) + Send + Sync>>,
}

impl Droppable {
    pub fn new() -> Self {
        Self {
            accepts: vec!["*".to_string()],
            on_drop: None,
        }
    }

    pub fn accepts(mut self, kinds: Vec<String>) -> Self {
        self.accepts = kinds;
        self
    }

    pub fn accepts_kind(mut self, kind: &str) -> Self {
        self.accepts.push(kind.to_string());
        self
    }

    pub fn on_drop(mut self, handler: impl Fn(DragEvent) + Send + Sync + 'static) -> Self {
        self.on_drop = Some(Box::new(handler));
        self
    }

    pub fn can_accept(&self, event: &DragEvent) -> bool {
        self.accepts
            .iter()
            .any(|accept| accept == "*" || accept == &format!("{:?}", event.kind))
    }
}

impl Default for Droppable {
    fn default() -> Self {
        Self::new()
    }
}

pub struct DragDropManager {
    active_drag: Option<ActiveDrag>,
    droppables: HashMap<String, Droppable>,
    current_drop_target: Option<String>,
}

#[derive(Debug, Clone)]
struct ActiveDrag {
    id: String,
    source_id: String,
    data: serde_json::Value,
    kind: DragKind,
    start_position: Position,
    current_position: Position,
}

impl DragDropManager {
    pub fn new() -> Self {
        Self {
            active_drag: None,
            droppables: HashMap::new(),
            current_drop_target: None,
        }
    }

    pub fn register_droppable(&mut self, id: &str, droppable: Droppable) {
        self.droppables.insert(id.to_string(), droppable);
    }

    pub fn start_drag(
        &mut self,
        source_id: &str,
        data: serde_json::Value,
        kind: DragKind,
        position: Position,
    ) -> String {
        let drag_id = uuid::Uuid::new_v4().to_string();

        self.active_drag = Some(ActiveDrag {
            id: drag_id.clone(),
            source_id: source_id.to_string(),
            data,
            kind,
            start_position: position,
            current_position: position,
        });

        drag_id
    }

    pub fn update_drag_position(&mut self, position: Position) {
        if let Some(drag) = &mut self.active_drag {
            drag.current_position = position;
        }
    }

    pub fn end_drag(&mut self) -> Option<DragEvent> {
        if let Some(drag) = self.active_drag.take() {
            let event = DragEvent {
                data: drag.data,
                kind: drag.kind,
                source_id: drag.source_id,
                position: drag.current_position,
                drop_effect: None,
            };
            Some(event)
        } else {
            None
        }
    }

    pub fn cancel_drag(&mut self) {
        self.active_drag = None;
    }

    pub fn find_drop_target(&self, position: Position) -> Option<String> {
        for (id, droppable) in &self.droppables {
            if droppable.can_accept(&DragEvent {
                data: serde_json::Value::Null,
                kind: DragKind::Internal,
                source_id: String::new(),
                position,
                drop_effect: None,
            }) {
                return Some(id.clone());
            }
        }
        None
    }

    pub fn handle_drop(&self, target_id: &str, event: DragEvent) -> Option<serde_json::Value> {
        if let Some(droppable) = self.droppables.get(target_id) {
            if let Some(handler) = &droppable.on_drop {
                handler(event);
                return Some(serde_json::json!({ "success": true }));
            }
        }
        None
    }

    pub fn get_drag_preview(&self) -> Option<(&serde_json::Value, &Position)> {
        self.active_drag
            .as_ref()
            .map(|d| (&d.data, &d.current_position))
    }
}

impl Default for DragDropManager {
    fn default() -> Self {
        Self::new()
    }
}

pub struct FileDropHandler {
    on_files_dropped: Option<Box<dyn Fn(Vec<String>) + Send + Sync>>,
}

impl FileDropHandler {
    pub fn new() -> Self {
        Self {
            on_files_dropped: None,
        }
    }

    pub fn on_files_dropped(
        mut self,
        handler: impl Fn(Vec<String>) + Send + Sync + 'static,
    ) -> Self {
        self.on_files_dropped = Some(Box::new(handler));
        self
    }

    pub fn handle_files(&self, paths: Vec<String>) {
        if let Some(handler) = &self.on_files_dropped {
            handler(paths);
        }
    }
}

impl Default for FileDropHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drag_event_creation() {
        let event = DragEvent {
            data: serde_json::json!({"id": 1}),
            kind: DragKind::Internal,
            source_id: "source-1".to_string(),
            position: Position { x: 10.0, y: 20.0 },
            drop_effect: Some(DropEffect::Move),
        };

        assert_eq!(event.source_id, "source-1");
        assert_eq!(event.position.x, 10.0);
        assert_eq!(event.position.y, 20.0);
    }

    #[test]
    fn test_drag_kind_variants() {
        let internal = DragKind::Internal;
        let external = DragKind::External;
        let file = DragKind::File;

        assert!(matches!(internal, DragKind::Internal));
        assert!(matches!(external, DragKind::External));
        assert!(matches!(file, DragKind::File));
    }

    #[test]
    fn test_drop_effect_variants() {
        assert!(matches!(DropEffect::Copy, DropEffect::Copy));
        assert!(matches!(DropEffect::Move, DropEffect::Move));
        assert!(matches!(DropEffect::Link, DropEffect::Link));
        assert!(matches!(DropEffect::None, DropEffect::None));
    }

    #[test]
    fn test_draggable_builder() {
        let draggable = Draggable::new(serde_json::json!("test"))
            .kind("custom-kind")
            .drag_image("/path/to/image.png")
            .allowed_effects(vec![DropEffect::Copy]);

        assert_eq!(draggable.kind, "custom-kind");
        assert_eq!(draggable.drag_image, Some("/path/to/image.png".to_string()));
        assert_eq!(draggable.allowed_effects, vec![DropEffect::Copy]);
    }

    #[test]
    fn test_draggable_default_kind() {
        let draggable = Draggable::new(serde_json::json!("test"));
        assert_eq!(draggable.kind, "default");
    }

    #[test]
    fn test_draggable_default_effects() {
        let draggable = Draggable::new(serde_json::json!("test"));
        assert_eq!(
            draggable.allowed_effects,
            vec![DropEffect::Copy, DropEffect::Move]
        );
    }

    #[test]
    fn test_droppable_accepts_any() {
        let droppable = Droppable::new();
        let event = DragEvent {
            data: serde_json::json!({}),
            kind: DragKind::Internal,
            source_id: "test".to_string(),
            position: Position { x: 0.0, y: 0.0 },
            drop_effect: None,
        };

        assert!(droppable.can_accept(&event));
    }

    #[test]
    fn test_droppable_accepts_specific_kind() {
        let droppable = Droppable::new().accepts_kind("custom-kind");
        let event = DragEvent {
            data: serde_json::json!({}),
            kind: DragKind::Internal,
            source_id: "test".to_string(),
            position: Position { x: 0.0, y: 0.0 },
            drop_effect: None,
        };

        assert!(droppable.can_accept(&event));
    }

    #[test]
    fn test_droppable_rejects_wrong_kind() {
        let droppable = Droppable::new().accepts(vec!["accept-kind".to_string()]);
        let event = DragEvent {
            data: serde_json::json!({}),
            kind: DragKind::Internal,
            source_id: "test".to_string(),
            position: Position { x: 0.0, y: 0.0 },
            drop_effect: None,
        };

        assert!(!droppable.can_accept(&event));
    }

    #[test]
    fn test_droppable_on_drop_handler() {
        use std::sync::{Arc, Mutex};

        let handled = Arc::new(Mutex::new(false));
        let handled_clone = handled.clone();

        let droppable = Droppable::new().on_drop(move |_event| {
            *handled_clone.lock().unwrap() = true;
        });

        let event = DragEvent {
            data: serde_json::json!({}),
            kind: DragKind::Internal,
            source_id: "test".to_string(),
            position: Position { x: 0.0, y: 0.0 },
            drop_effect: None,
        };

        if let Some(handler) = &droppable.on_drop {
            handler(event);
        }

        assert!(*handled.lock().unwrap());
    }

    #[test]
    fn test_drag_drop_manager_new() {
        let manager = DragDropManager::new();
        assert!(manager.active_drag.is_none());
        assert!(manager.droppables.is_empty());
        assert!(manager.current_drop_target.is_none());
    }

    #[test]
    fn test_drag_drop_manager_register_droppable() {
        let mut manager = DragDropManager::new();
        let droppable = Droppable::new();

        manager.register_droppable("droppable-1", droppable);

        assert!(manager.droppables.contains_key("droppable-1"));
    }

    #[test]
    fn test_drag_drop_manager_start_drag() {
        let mut manager = DragDropManager::new();
        let data = serde_json::json!({"item": "test"});

        let drag_id = manager.start_drag(
            "source-1",
            data.clone(),
            DragKind::Internal,
            Position { x: 0.0, y: 0.0 },
        );

        assert!(!drag_id.is_empty());
        assert!(manager.active_drag.is_some());
    }

    #[test]
    fn test_drag_drop_manager_update_position() {
        let mut manager = DragDropManager::new();

        manager.start_drag(
            "source-1",
            serde_json::json!({}),
            DragKind::Internal,
            Position { x: 0.0, y: 0.0 },
        );

        manager.update_drag_position(Position { x: 100.0, y: 200.0 });

        let drag = manager.active_drag.unwrap();
        assert_eq!(drag.current_position.x, 100.0);
        assert_eq!(drag.current_position.y, 200.0);
    }

    #[test]
    fn test_drag_drop_manager_end_drag() {
        let mut manager = DragDropManager::new();

        manager.start_drag(
            "source-1",
            serde_json::json!({"id": 1}),
            DragKind::Internal,
            Position { x: 50.0, y: 50.0 },
        );

        let event = manager.end_drag();

        assert!(event.is_some());
        assert!(manager.active_drag.is_none());

        let event = event.unwrap();
        assert_eq!(event.source_id, "source-1");
        assert_eq!(event.position.x, 50.0);
    }

    #[test]
    fn test_drag_drop_manager_cancel_drag() {
        let mut manager = DragDropManager::new();

        manager.start_drag(
            "source-1",
            serde_json::json!({}),
            DragKind::Internal,
            Position { x: 0.0, y: 0.0 },
        );

        manager.cancel_drag();

        assert!(manager.active_drag.is_none());
    }

    #[test]
    fn test_drag_drop_manager_find_drop_target() {
        let mut manager = DragDropManager::new();

        let droppable = Droppable::new().accepts(vec!["*".to_string()]);
        manager.register_droppable("target-1", droppable);

        let position = Position { x: 10.0, y: 10.0 };
        let target = manager.find_drop_target(position);

        assert!(target.is_some());
    }

    #[test]
    fn test_drag_drop_manager_handle_drop() {
        use std::sync::{Arc, Mutex};

        let handled = Arc::new(Mutex::new(false));
        let handled_clone = handled.clone();

        let droppable = Droppable::new().on_drop(move |_event| {
            *handled_clone.lock().unwrap() = true;
        });

        let mut manager = DragDropManager::new();
        manager.register_droppable("target-1", droppable);

        let event = DragEvent {
            data: serde_json::json!({"test": true}),
            kind: DragKind::Internal,
            source_id: "source-1".to_string(),
            position: Position { x: 0.0, y: 0.0 },
            drop_effect: None,
        };

        let result = manager.handle_drop("target-1", event);

        assert!(*handled.lock().unwrap());
        assert!(result.is_some());
    }

    #[test]
    fn test_drag_drop_manager_get_drag_preview() {
        let mut manager = DragDropManager::new();

        manager.start_drag(
            "source-1",
            serde_json::json!({"preview": true}),
            DragKind::Internal,
            Position { x: 100.0, y: 100.0 },
        );

        let preview = manager.get_drag_preview();

        assert!(preview.is_some());
        let (data, position) = preview.unwrap();
        assert_eq!(data.get("preview").unwrap(), true);
        assert_eq!(position.x, 100.0);
    }

    #[test]
    fn test_file_drop_handler() {
        use std::sync::{Arc, Mutex};

        let files_received = Arc::new(Mutex::new(Vec::new()));
        let files_clone = files_received.clone();

        let handler = FileDropHandler::new().on_files_dropped(move |paths| {
            *files_clone.lock().unwrap() = paths;
        });

        handler.handle_files(vec!["file1.txt".to_string(), "file2.txt".to_string()]);

        let files = files_received.lock().unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0], "file1.txt");
    }
}
