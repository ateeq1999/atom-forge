use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoItem {
    pub id: String,
    pub title: String,
    pub completed: bool,
    pub created_at: u64,
}

impl TodoItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.into(),
            completed: false,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TodoState {
    pub items: Vec<TodoItem>,
    pub filter: TodoFilter,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TodoFilter {
    All,
    Active,
    Completed,
}

impl Default for TodoFilter {
    fn default() -> Self {
        TodoFilter::All
    }
}

pub struct TodoStore {
    pub state: std::sync::Arc<tokio::sync::RwLock<TodoState>>,
}

impl TodoStore {
    pub fn new() -> Self {
        Self {
            state: std::sync::Arc::new(tokio::sync::RwLock::new(TodoState::default())),
        }
    }

    pub async fn add_item(&self, title: String) {
        let mut state = self.state.write().await;
        state.items.push(TodoItem::new(title));
    }

    pub async fn toggle_item(&self, id: &str) {
        let mut state = self.state.write().await;
        if let Some(item) = state.items.iter_mut().find(|i| i.id == id) {
            item.completed = !item.completed;
        }
    }

    pub async fn delete_item(&self, id: &str) {
        let mut state = self.state.write().await;
        state.items.retain(|i| i.id != id);
    }

    pub async fn set_filter(&self, filter: TodoFilter) {
        let mut state = self.state.write().await;
        state.filter = filter;
    }

    pub async fn get_items(&self) -> Vec<TodoItem> {
        let state = self.state.read().await;
        match state.filter {
            TodoFilter::All => state.items.clone(),
            TodoFilter::Active => state.items.iter().filter(|i| !i.completed).cloned().collect(),
            TodoFilter::Completed => state.items.iter().filter(|i| i.completed).cloned().collect(),
        }
    }

    pub async fn get_filter(&self) -> TodoFilter {
        let state = self.state.read().await;
        state.filter
    }

    pub async fn clear_completed(&self) {
        let mut state = self.state.write().await;
        state.items.retain(|i| !i.completed);
    }

    pub async fn item_count(&self) -> usize {
        let state = self.state.read().await;
        state.items.iter().filter(|i| !i.completed).count()
    }
}

impl Default for TodoStore {
    fn default() -> Self {
        Self::new()
    }
}
