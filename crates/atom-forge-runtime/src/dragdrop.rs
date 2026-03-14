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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DragKind {
    Internal,
    External,
    File,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
            .any(|accept| accept == "*" || accept == &event.kind.to_string())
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
