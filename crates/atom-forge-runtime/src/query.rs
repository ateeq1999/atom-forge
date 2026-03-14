//! Query Layer - TanStack Query-inspired data fetching

use futures::Future;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;
use tokio::sync::RwLock;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QueryStatus {
    Loading,
    Error,
    Success,
    Stale,
}

#[derive(Debug, Clone)]
pub struct QueryState<T> {
    pub status: QueryStatus,
    pub data: Option<T>,
    pub error: Option<String>,
    pub fetch_count: u32,
    pub last_fetched: Option<Instant>,
    pub is_fetching: bool,
}

impl<T> Default for QueryState<T> {
    fn default() -> Self {
        Self {
            status: QueryStatus::Loading,
            data: None,
            error: None,
            fetch_count: 0,
            last_fetched: None,
            is_fetching: false,
        }
    }
}

pub struct Query<T: Clone + Send + Sync = ()> {
    pub key: QueryKey,
    pub state: Arc<RwLock<QueryState<T>>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct QueryKey {
    pub name: String,
    pub variables: HashMap<String, serde_json::Value>,
}

impl QueryKey {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            variables: HashMap::new(),
        }
    }

    pub fn with_vars(mut self, vars: HashMap<String, serde_json::Value>) -> Self {
        self.variables = vars;
        self
    }
}

pub type QueryFn<T> = Arc<dyn Fn(HashMap<String, serde_json::Value>) -> Result<T, String> + Send + Sync>;

pub struct QueryDef<T> {
    pub key: QueryKey,
    pub query_fn: QueryFn<T>,
    pub stale_time: Duration,
    pub cache_time: Duration,
}

impl<T: Clone + Send + Sync + 'static> QueryDef<T> {
    pub fn new(name: &str, query_fn: impl Fn(HashMap<String, serde_json::Value>) -> Result<T, String> + Send + Sync + 'static) -> Self {
        Self {
            key: QueryKey::new(name),
            query_fn: Arc::new(query_fn),
            stale_time: Duration::from_secs(30),
            cache_time: Duration::from_secs(5 * 60),
        }
    }

    pub fn stale_time(mut self, time: Duration) -> Self {
        self.stale_time = time;
        self
    }

    pub fn cache_time(mut self, time: Duration) -> Self {
        self.cache_time = time;
        self
    }
}

pub struct QueryRegistry {
    definitions: HashMap<String, Box<dyn QueryDefDyn>>,
    cache: QueryCache,
}

trait QueryDefDyn: Send + Sync {
    fn execute(&self, vars: serde_json::Value) -> BoxFuture<Result<serde_json::Value, String>>;
}

type BoxFuture<T> = std::pin::Pin<Box<dyn Send + Future<Output = T>>>;

impl<F, T> QueryDefDyn for F 
where 
    F: Fn(HashMap<String, serde_json::Value>) -> Result<T, String> + Send + Sync + 'static,
    T: Clone + Send + Sync + Serialize,
{
    fn execute(&self, vars: serde_json::Value) -> BoxFuture<Result<serde_json::Value, String>> {
        let vars: HashMap<String, serde_json::Value> = vars.as_object()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();
        
        Box::pin(async move {
            (self)(vars).map(|v| serde_json::to_value(v).unwrap_or_default())
        })
    }
}

impl QueryRegistry {
    pub fn new() -> Self {
        Self {
            definitions: HashMap::new(),
            cache: QueryCache::new(100),
        }
    }

    pub fn register<T: Clone + Send + Sync + Serialize + 'static>(&mut self, def: QueryDef<T>) {
        let key = def.key.name.clone();
        self.definitions.insert(key, Box::new(def));
    }

    pub async fn execute(&self, name: &str, vars: serde_json::Value) -> Result<serde_json::Value, String> {
        if let Some(def) = self.definitions.get(name) {
            def.execute(vars).await
        } else {
            Err(format!("Query '{}' not found", name))
        }
    }

    pub fn cache(&self) -> &QueryCache {
        &self.cache
    }
}

impl Default for QueryRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct QueryCacheEntry {
    pub data: serde_json::Value,
    pub fetched_at: Instant,
    pub stale: bool,
}

pub struct QueryCache {
    entries: HashMap<QueryKey, QueryCacheEntry>,
    max_entries: usize,
    default_ttl: Duration,
}

impl QueryCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: HashMap::new(),
            max_entries,
            default_ttl: Duration::from_secs(30),
        }
    }

    pub fn get(&self, key: &QueryKey) -> Option<serde_json::Value> {
        self.entries.get(key).map(|entry| {
            if entry.fetched_at.elapsed() > self.default_ttl {
                entry.stale = true;
            }
            entry.data.clone()
        })
    }

    pub fn set(&mut self, key: QueryKey, data: serde_json::Value) {
        if self.entries.len() >= self.max_entries {
            if let Some(oldest) = self.entries.iter()
                .min_by_key(|(_, v)| v.fetched_at)
                .map(|(k, _)| k.clone())
            {
                self.entries.remove(&oldest);
            }
        }

        self.entries.insert(key, QueryCacheEntry {
            data,
            fetched_at: Instant::now(),
            stale: false,
        });
    }

    pub fn invalidate(&mut self, key: &QueryKey) {
        self.entries.remove(key);
    }

    pub fn invalidate_all(&mut self) {
        self.entries.clear();
    }
}

pub struct Mutation<T: Clone + Send + Sync = ()> {
    pub mutation_fn: Arc<dyn Fn(T) -> Result<T, String> + Send + Sync>,
    pub invalidates: Vec<String>,
}

impl<T: Clone + Send + Sync> Mutation<T> {
    pub fn new(mutation_fn: impl Fn(T) -> Result<T, String> + Send + Sync + 'static) -> Self {
        Self {
            mutation_fn: Arc::new(mutation_fn),
            invalidates: Vec::new(),
        }
    }

    pub fn invalidates(mut self, queries: Vec<String>) -> Self {
        self.invalidates = queries;
        self
    }

    pub fn execute(&self, input: T) -> Result<T, String> {
        (self.mutation_fn)(input)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutationState<T> {
    pub is_loading: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_cache() {
        let mut cache = QueryCache::new(10);
        
        let key = QueryKey::new("test");
        cache.set(key.clone(), serde_json::json!({"value": 42}));
        
        assert!(cache.get(&key).is_some());
    }

    #[test]
    fn test_query_key() {
        let key = QueryKey::new("users")
            .with_vars([("id".to_string(), serde_json::json!(1))].into_iter().collect());
        
        assert_eq!(key.name, "users");
    }
}
