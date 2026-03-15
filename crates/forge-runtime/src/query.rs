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
        self.entries.get(key).map(|entry| entry.data.clone())
    }

    /// Returns cached data together with its staleness status.
    pub fn get_with_status(&self, key: &QueryKey) -> Option<(serde_json::Value, bool)> {
        self.entries.get(key).map(|entry| {
            let is_stale = entry.fetched_at.elapsed() > self.default_ttl;
            (entry.data.clone(), is_stale)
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

// ─────────────────────────────────────────────────────────────────────────────
// @query directive — inject query state into a template context
// ─────────────────────────────────────────────────────────────────────────────

/// Represents the live state exposed to templates via `@query(fn, args, as: name)`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryContext {
    /// `"loading"` | `"error"` | `"success"` | `"stale"`
    pub status: String,
    pub data: serde_json::Value,
    pub error: Option<String>,
    pub is_fetching: bool,
}

impl QueryContext {
    pub fn loading() -> Self {
        Self {
            status: "loading".into(),
            data: serde_json::Value::Null,
            error: None,
            is_fetching: true,
        }
    }

    pub fn success(data: serde_json::Value) -> Self {
        Self {
            status: "success".into(),
            data,
            error: None,
            is_fetching: false,
        }
    }

    pub fn stale(data: serde_json::Value) -> Self {
        Self {
            status: "stale".into(),
            data,
            error: None,
            is_fetching: true,
        }
    }

    pub fn error(msg: impl Into<String>) -> Self {
        Self {
            status: "error".into(),
            data: serde_json::Value::Null,
            error: Some(msg.into()),
            is_fetching: false,
        }
    }
}

/// Directive handler for `@query(fn_name, args, as: alias)`.
///
/// Checks the cache; returns `QueryContext::stale` (background refetch) if
/// data is present but expired, `QueryContext::loading` if absent.
pub struct QueryDirective {
    registry: Arc<tokio::sync::RwLock<QueryRegistry>>,
}

impl QueryDirective {
    pub fn new(registry: Arc<tokio::sync::RwLock<QueryRegistry>>) -> Self {
        Self { registry }
    }

    /// Synchronously resolve from cache.  Returns `None` if a full async
    /// fetch is required (caller should spawn one and render with loading state).
    pub fn resolve_cached(
        &self,
        name: &str,
        vars: &HashMap<String, serde_json::Value>,
    ) -> Option<QueryContext> {
        // We can't await here, so use `try_read` and check the cache synchronously.
        let guard = self.registry.try_read().ok()?;
        let key = QueryKey::new(name).with_vars(vars.clone());
        match guard.cache().get_with_status(&key) {
            Some((data, false)) => Some(QueryContext::success(data)),
            Some((data, true)) => Some(QueryContext::stale(data)),
            None => None,
        }
    }

    /// Async: execute the query (populating or refreshing the cache) and return
    /// the result as a `QueryContext`.
    pub async fn execute(
        &self,
        name: &str,
        vars: serde_json::Value,
    ) -> QueryContext {
        let result = self.registry.read().await.execute(name, vars).await;
        match result {
            Ok(data) => {
                // Write back to cache.
                let key = QueryKey::new(name);
                self.registry.write().await.cache_mut().set(key, data.clone());
                QueryContext::success(data)
            }
            Err(e) => QueryContext::error(e),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// @mutation directive
// ─────────────────────────────────────────────────────────────────────────────

/// Live state for `@mutation(fn, as: name)`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutationContext {
    pub is_loading: bool,
    pub data: serde_json::Value,
    pub error: Option<String>,
}

impl MutationContext {
    pub fn idle() -> Self {
        Self { is_loading: false, data: serde_json::Value::Null, error: None }
    }
}

pub type MutationFnDyn = Arc<
    dyn Fn(serde_json::Value) -> std::pin::Pin<Box<dyn Future<Output = Result<serde_json::Value, String>> + Send>>
        + Send
        + Sync,
>;

/// Registry entry for a named async mutation.
pub struct MutationDef {
    pub name: String,
    pub mutation_fn: MutationFnDyn,
    /// Query names to invalidate on success.
    pub invalidates: Vec<String>,
}

impl MutationDef {
    pub fn new(
        name: &str,
        f: impl Fn(serde_json::Value) -> std::pin::Pin<Box<dyn Future<Output = Result<serde_json::Value, String>> + Send>>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        Self {
            name: name.to_string(),
            mutation_fn: Arc::new(f),
            invalidates: Vec::new(),
        }
    }

    pub fn invalidates(mut self, queries: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.invalidates = queries.into_iter().map(|s| s.into()).collect();
        self
    }
}

pub struct MutationRegistry {
    defs: HashMap<String, MutationDef>,
    /// Shared query registry so mutations can invalidate caches.
    query_registry: Arc<tokio::sync::RwLock<QueryRegistry>>,
}

impl MutationRegistry {
    pub fn new(query_registry: Arc<tokio::sync::RwLock<QueryRegistry>>) -> Self {
        Self {
            defs: HashMap::new(),
            query_registry,
        }
    }

    pub fn register(&mut self, def: MutationDef) {
        self.defs.insert(def.name.clone(), def);
    }

    /// Execute a mutation, invalidate caches, and return the result context.
    pub async fn mutate(&self, name: &str, input: serde_json::Value) -> MutationContext {
        let def = match self.defs.get(name) {
            Some(d) => d,
            None => return MutationContext { is_loading: false, data: serde_json::Value::Null, error: Some(format!("Mutation '{}' not found", name)) },
        };

        let result = (def.mutation_fn)(input).await;

        match result {
            Ok(data) => {
                // Invalidate referenced query caches.
                let mut qr = self.query_registry.write().await;
                for q in &def.invalidates {
                    qr.cache_mut().invalidate(&QueryKey::new(q));
                }
                MutationContext { is_loading: false, data, error: None }
            }
            Err(e) => MutationContext { is_loading: false, data: serde_json::Value::Null, error: Some(e) },
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// @subscribe directive
// ─────────────────────────────────────────────────────────────────────────────

/// Live state for `@subscribe(fn, args, as: name)`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionContext {
    /// `"idle"` | `"active"` | `"error"` | `"complete"`
    pub status: String,
    pub data: serde_json::Value,
    pub error: Option<String>,
}

impl SubscriptionContext {
    pub fn idle() -> Self {
        Self { status: "idle".into(), data: serde_json::Value::Null, error: None }
    }

    pub fn active(data: serde_json::Value) -> Self {
        Self { status: "active".into(), data, error: None }
    }

    pub fn error(msg: impl Into<String>) -> Self {
        Self { status: "error".into(), data: serde_json::Value::Null, error: Some(msg.into()) }
    }

    pub fn complete() -> Self {
        Self { status: "complete".into(), data: serde_json::Value::Null, error: None }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// QueryRegistry cache_mut accessor (needed by QueryDirective)
// ─────────────────────────────────────────────────────────────────────────────

impl QueryRegistry {
    pub fn cache_mut(&mut self) -> &mut QueryCache {
        &mut self.cache
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// QueryDefDyn impl for QueryDef<T>
// ─────────────────────────────────────────────────────────────────────────────

impl<T: Clone + Send + Sync + Serialize + 'static> QueryDefDyn for QueryDef<T> {
    fn execute(&self, vars: serde_json::Value) -> BoxFuture<Result<serde_json::Value, String>> {
        let vars_map: HashMap<String, serde_json::Value> = vars
            .as_object()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();
        let result = (self.query_fn)(vars_map)
            .map(|v| serde_json::to_value(v).unwrap_or_default());
        Box::pin(async move { result })
    }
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
