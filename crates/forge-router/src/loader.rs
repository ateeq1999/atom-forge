//! Forge Router - Loader, SearchParams, and Navigation Guards

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoaderState {
    Loading,
    Success,
    Error,
    Stale,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Loader<T = ()> {
    pub state: LoaderState,
    pub data: Option<T>,
    pub error: Option<String>,
    pub fetched_at: Option<u64>,
}

impl<T> Loader<T> {
    pub fn new() -> Self {
        Self {
            state: LoaderState::Loading,
            data: None,
            error: None,
            fetched_at: None,
        }
    }

    pub fn loading() -> Self {
        Self {
            state: LoaderState::Loading,
            data: None,
            error: None,
            fetched_at: None,
        }
    }

    pub fn success(data: T) -> Self {
        Self {
            state: LoaderState::Success,
            data: Some(data),
            error: None,
            fetched_at: Some(current_timestamp()),
        }
    }

    pub fn stale(data: T) -> Self {
        Self {
            state: LoaderState::Stale,
            data: Some(data),
            error: None,
            fetched_at: Some(current_timestamp()),
        }
    }

    pub fn error(err: impl Into<String>) -> Self {
        Self {
            state: LoaderState::Error,
            data: None,
            error: Some(err.into()),
            fetched_at: None,
        }
    }

    pub fn is_loading(&self) -> bool {
        matches!(self.state, LoaderState::Loading)
    }

    pub fn is_success(&self) -> bool {
        matches!(self.state, LoaderState::Success)
    }

    pub fn is_error(&self) -> bool {
        matches!(self.state, LoaderState::Error)
    }

    pub fn is_stale(&self) -> bool {
        matches!(self.state, LoaderState::Stale)
    }

    pub fn refetch(&self) -> Loader<T> {
        Loader::loading()
    }
}

fn current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl<T> Default for Loader<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchParams {
    params: HashMap<String, String>,
}

impl SearchParams {
    pub fn new() -> Self {
        Self {
            params: HashMap::new(),
        }
    }

    pub fn from_query_string(query: &str) -> Self {
        let mut params = HashMap::new();

        for pair in query.split('&') {
            if let Some((key, value)) = pair.split_once('=') {
                params.insert(
                    urlencoding::decode(key).unwrap_or_default().to_string(),
                    urlencoding::decode(value).unwrap_or_default().to_string(),
                );
            }
        }

        Self { params }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.params.get(key).map(|s| s.as_str())
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.params.insert(key.into(), value.into());
    }

    pub fn delete(&mut self, key: &str) {
        self.params.remove(key);
    }

    pub fn to_query_string(&self) -> String {
        self.params
            .iter()
            .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
            .collect::<Vec<_>>()
            .join("&")
    }

    pub fn entries(&self) -> Vec<(&str, &str)> {
        self.params
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect()
    }
}

impl Default for SearchParams {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub enum GuardResult {
    Allow,
    Redirect(String),
    Block(Option<String>),
}

pub type LoaderFn = Arc<dyn Fn(HashMap<String, String>) -> Loader + Send + Sync>;

pub struct LoaderRegistry {
    loaders: HashMap<String, LoaderFn>,
}

impl LoaderRegistry {
    pub fn new() -> Self {
        Self {
            loaders: HashMap::new(),
        }
    }

    pub fn register(&mut self, name: &str, loader: LoaderFn) {
        self.loaders.insert(name.to_string(), loader);
    }

    pub fn get(&self, name: &str) -> Option<&LoaderFn> {
        self.loaders.get(name)
    }
}

impl Default for LoaderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Outlet {
    pub name: Option<String>,
    pub active_screen: Option<String>,
}

impl Outlet {
    pub fn new() -> Self {
        Self {
            name: None,
            active_screen: None,
        }
    }

    pub fn named(name: &str) -> Self {
        Self {
            name: Some(name.to_string()),
            active_screen: None,
        }
    }
}

impl Default for Outlet {
    fn default() -> Self {
        Self::new()
    }
}
