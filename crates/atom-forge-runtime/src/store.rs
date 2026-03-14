//! Store Layer - Reactive state management with persistence

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

pub trait Store: Send + Sync {
    fn name(&self) -> &str;
}

pub struct StoreRegistry {
    stores: HashMap<String, Arc<dyn Store>>,
}

impl StoreRegistry {
    pub fn new() -> Self {
        Self {
            stores: HashMap::new(),
        }
    }

    pub fn register(&mut self, store: Arc<dyn Store>) {
        self.stores.insert(store.name().to_string(), store);
    }

    pub fn get(&self, name: &str) -> Option<Arc<dyn Store>> {
        self.stores.get(name).cloned()
    }

    pub fn list(&self) -> Vec<String> {
        self.stores.keys().cloned().collect()
    }
}

impl Default for StoreRegistry {
    fn default() -> Self {
        Self::new()
    }
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedStore<T> {
    pub data: T,
    pub version: u32,
    pub updated_at: u64,
}

impl<T> PersistedStore<T> {
    pub fn new(data: T) -> Self {
        Self {
            data,
            version: 1,
            updated_at: current_timestamp(),
        }
    }
}

pub struct Persister {
    app_name: String,
}

impl Persister {
    pub fn new(app_name: &str) -> Self {
        Self {
            app_name: app_name.to_string(),
        }
    }

    fn get_path(&self, store_name: &str) -> PathBuf {
        let data_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(&self.app_name);

        std::fs::create_dir_all(&data_dir).ok();
        data_dir.join(format!("{}.json", store_name))
    }

    pub fn save<T: Serialize>(&self, store_name: &str, data: &T) -> Result<(), String> {
        let persisted = PersistedStore::new(data);
        let json = serde_json::to_string_pretty(&persisted).map_err(|e| e.to_string())?;

        std::fs::write(self.get_path(store_name), json).map_err(|e| e.to_string())
    }

    pub fn load<T: for<'de> Deserialize<'de>>(&self, store_name: &str) -> Option<T> {
        let path = self.get_path(store_name);
        let content = std::fs::read_to_string(path).ok()?;
        let persisted: PersistedStore<T> = serde_json::from_str(&content).ok()?;
        Some(persisted.data)
    }
}

#[derive(Debug, Clone)]
pub struct StoreDevtools {
    history: Vec<StoreHistoryEntry>,
}

#[derive(Debug, Clone)]
struct StoreHistoryEntry {
    store: String,
    action: String,
    timestamp: u64,
}

impl StoreDevtools {
    pub fn new() -> Self {
        Self {
            history: Vec::new(),
        }
    }

    pub fn record(&mut self, store: &str, action: &str) {
        self.history.push(StoreHistoryEntry {
            store: store.to_string(),
            action: action.to_string(),
            timestamp: current_timestamp(),
        });
    }

    pub fn get_history(&self, store: Option<&str>) -> Vec<StoreHistoryEntry> {
        match store {
            Some(name) => self
                .history
                .iter()
                .filter(|e| e.store == name)
                .cloned()
                .collect(),
            None => self.history.clone(),
        }
    }
}

pub struct StoreBuilder<T> {
    name: String,
    data: T,
    persist: bool,
}

impl<T> StoreBuilder<T> {
    pub fn new(name: &str, data: T) -> Self {
        Self {
            name: name.to_string(),
            data,
            persist: false,
        }
    }

    pub fn persist(mut self) -> Self {
        self.persist = true;
        self
    }

    pub fn build(self) -> InMemoryStore<T> {
        InMemoryStore {
            name: self.name,
            data: Arc::new(Mutex::new(self.data)),
            persist: self.persist,
        }
    }
}

pub struct InMemoryStore<T> {
    name: String,
    data: Arc<Mutex<T>>,
    persist: bool,
}

impl<T> InMemoryStore<T> {
    pub fn new(name: &str, data: T) -> Self {
        Self {
            name: name.to_string(),
            data: Arc::new(Mutex::new(data)),
            persist: false,
        }
    }

    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.data.lock().unwrap().clone()
    }

    pub fn set(&self, value: T)
    where
        T: Clone,
    {
        *self.data.lock().unwrap() = value;
    }

    pub fn update<F>(&self, f: F)
    where
        F: FnOnce(&mut T),
    {
        f(&mut self.data.lock().unwrap());
    }
}

impl<T: Send + Sync> Store for InMemoryStore<T> {
    fn name(&self) -> &str {
        &self.name
    }
}

impl<T: Clone + Send + Sync> Clone for InMemoryStore<T> {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            data: Arc::clone(&self.data),
            persist: self.persist,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_registry() {
        let mut registry = StoreRegistry::new();

        let store: InMemoryStore<i32> = InMemoryStore::new("counter", 0);
        registry.register(Arc::new(store));

        assert!(registry.get("counter").is_some());
        assert_eq!(registry.list(), vec!["counter"]);
    }

    #[test]
    fn test_in_memory_store() {
        let store = InMemoryStore::new("test", 42);

        assert_eq!(store.get(), 42);

        store.set(100);
        assert_eq!(store.get(), 100);

        store.update(|v| *v *= 2);
        assert_eq!(store.get(), 200);
    }

    #[test]
    fn test_store_devtools() {
        let mut devtools = StoreDevtools::new();

        devtools.record("counter", "increment");
        devtools.record("counter", "decrement");

        let history = devtools.get_history(Some("counter"));
        assert_eq!(history.len(), 2);
    }
}
