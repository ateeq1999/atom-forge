//! Store Layer - Pinia-inspired reactive stores

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub trait Store: Send + Sync {
    fn name(&self) -> &str;
    fn state(&self) -> serde_json::Value;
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

    pub fn register<T: Store + 'static>(&mut self, store: T) {
        let name = store.name().to_string();
        self.stores.insert(name, Arc::new(store));
    }

    pub fn get(&self, name: &str) -> Option<Arc<dyn Store>> {
        self.stores.get(name).cloned()
    }

    pub fn list(&self) -> Vec<&str> {
        self.stores.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for StoreRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreState {
    pub name: String,
    pub state: serde_json::Value,
    pub getters: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct PersistedStore {
    pub name: String,
    pub data: serde_json::Value,
    pub last_updated: u64,
}

impl PersistedStore {
    pub fn new(name: &str, data: serde_json::Value) -> Self {
        Self {
            name: name.to_string(),
            data,
            last_updated: current_timestamp(),
        }
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "No config dir"))?;

        let store_dir = config_dir.join("atom-forge").join("stores");
        std::fs::create_dir_all(&store_dir)?;

        let file_path = store_dir.join(format!("{}.json", self.name));
        let json = serde_json::to_string_pretty(&self.data)?;
        std::fs::write(file_path, json)?;

        Ok(())
    }

    pub fn load(name: &str) -> Result<Self, std::io::Error> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "No config dir"))?;

        let file_path = config_dir
            .join("atom-forge")
            .join("stores")
            .join(format!("{}.json", name));

        if !file_path.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Store not found",
            ));
        }

        let data = serde_json::from_str(&std::fs::read_to_string(file_path)?)?;

        Ok(Self {
            name: name.to_string(),
            data,
            last_updated: current_timestamp(),
        })
    }
}

fn current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StoreEvent {
    StateChanged { store: String, key: Option<String> },
    ActionCalled { store: String, action: String },
    GetterComputed { store: String, getter: String },
}

pub struct StoreDevtools {
    history: Vec<StoreEvent>,
    max_history: usize,
}

impl StoreDevtools {
    pub fn new(max_history: usize) -> Self {
        Self {
            history: Vec::new(),
            max_history,
        }
    }

    pub fn record(&mut self, event: StoreEvent) {
        if self.history.len() >= self.max_history {
            self.history.remove(0);
        }
        self.history.push(event);
    }

    pub fn get_history(&self) -> &[StoreEvent] {
        &self.history
    }

    pub fn clear(&mut self) {
        self.history.clear();
    }
}

impl Default for StoreDevtools {
    fn default() -> Self {
        Self::new(100)
    }
}

#[macro_export]
macro_rules! forge_store {
    ($name:literal) => {
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        pub struct Store {
            state: State,
        }

        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        #[serde(default)]
        pub struct State {
            // Add fields here
        }

        impl Default for State {
            fn default() -> Self {
                Self {}
            }
        }

        impl $crate::store::Store for Store {
            fn name(&self) -> &str {
                $name
            }

            fn state(&self) -> serde_json::Value {
                serde_json::to_value(&self.state).unwrap_or_default()
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_registry() {
        let mut registry = StoreRegistry::new();

        assert_eq!(registry.list().len(), 0);
    }

    #[test]
    fn test_persisted_store() {
        let store = PersistedStore::new("test", serde_json::json!({"key": "value"}));
        assert_eq!(store.name, "test");
    }
}
