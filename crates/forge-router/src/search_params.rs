//! Search Parameters for Forge Router
//! Provides reactive URL search parameter binding

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq)]
pub enum SearchParamValue {
    Single(String),
    Multiple(Vec<String>),
}

impl Default for SearchParamValue {
    fn default() -> Self {
        SearchParamValue::Single(String::new())
    }
}

impl SearchParamValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            SearchParamValue::Single(s) => Some(s.as_str()),
            SearchParamValue::Multiple(v) => v.first().map(|s| s.as_str()),
        }
    }

    pub fn as_strings(&self) -> Vec<String> {
        match self {
            SearchParamValue::Single(s) => vec![s.clone()],
            SearchParamValue::Multiple(v) => v.clone(),
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        self.as_str().and_then(|s| s.parse().ok())
    }

    pub fn as_f64(&self) -> Option<f64> {
        self.as_str().and_then(|s| s.parse().ok())
    }

    pub fn as_bool(&self) -> Option<bool> {
        self.as_str().and_then(|s| match s.to_lowercase().as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        })
    }
}

pub struct SearchParams {
    params: Arc<RwLock<HashMap<String, SearchParamValue>>>,
    listeners: Arc<RwLock<Vec<Arc<dyn Fn(&SearchParams) + Send + Sync>>>>,
}

impl SearchParams {
    pub fn new() -> Self {
        Self {
            params: Arc::new(RwLock::new(HashMap::new())),
            listeners: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub fn from_query_string(query: &str) -> Self {
        let params = Self::parse_query(query);
        Self {
            params: Arc::new(RwLock::new(params)),
            listeners: Arc::new(RwLock::new(Vec::new())),
        }
    }

    fn parse_query(query: &str) -> HashMap<String, SearchParamValue> {
        let mut params = HashMap::new();
        
        if query.is_empty() {
            return params;
        }

        let query = query.trim_start_matches('?');
        
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }

            let parts: Vec<&str> = pair.splitn(2, '=').collect();
            let key = urlencoding::decode(parts[0])
                .map(|s| s.into_owned())
                .unwrap_or_else(|_| parts[0].to_string());

            let value: String = if parts.len() > 1 {
                urlencoding::decode(parts[1])
                    .map(|s| s.into_owned())
                    .unwrap_or_else(|_| parts[1].to_string())
            } else {
                String::new()
            };

            params.entry(key.clone())
                .and_modify(|existing| {
                    if let SearchParamValue::Multiple(v) = existing {
                        v.push(value.clone());
                    } else {
                        let old = std::mem::take(existing);
                        *existing = SearchParamValue::Multiple(vec![old.as_str().unwrap_or("").to_string(), value.clone()]);
                    }
                })
                .or_insert(SearchParamValue::Single(value));
        }

        params
    }

    pub async fn get(&self, key: &str) -> Option<SearchParamValue> {
        let params = self.params.read().await;
        params.get(key).cloned()
    }

    pub async fn get_str(&self, key: &str) -> Option<String> {
        self.get(key).await.map(|v| v.as_str().map(|s| s.to_string())).flatten()
    }

    pub async fn get_all(&self) -> HashMap<String, SearchParamValue> {
        self.params.read().await.clone()
    }

    pub async fn set(&self, key: impl Into<String>, value: impl Into<String>) {
        let mut params = self.params.write().await;
        params.insert(key.into(), SearchParamValue::Single(value.into()));
        drop(params);
        self.notify_listeners().await;
    }

    pub async fn set_multiple(&self, key: impl Into<String>, values: Vec<String>) {
        let mut params = self.params.write().await;
        params.insert(key.into(), SearchParamValue::Multiple(values));
        drop(params);
        self.notify_listeners().await;
    }

    pub async fn remove(&self, key: &str) {
        let mut params = self.params.write().await;
        params.remove(key);
        drop(params);
        self.notify_listeners().await;
    }

    pub async fn clear(&self) {
        let mut params = self.params.write().await;
        params.clear();
        drop(params);
        self.notify_listeners().await;
    }

    pub async fn has(&self, key: &str) -> bool {
        let params = self.params.read().await;
        params.contains_key(key)
    }

    pub async fn to_query_string(&self) -> String {
        let params = self.params.read().await;
        let mut pairs: Vec<String> = params.iter()
            .map(|(k, v)| {
                match v {
                    SearchParamValue::Single(s) => {
                        format!("{}={}",
                            urlencoding::encode(k),
                            urlencoding::encode(s)
                        )
                    },
                    SearchParamValue::Multiple(vals) => {
                        vals.iter()
                            .map(|v| format!("{}={}",
                                urlencoding::encode(k),
                                urlencoding::encode(v)
                            ))
                            .collect::<Vec<_>>()
                            .join("&")
                    }
                }
            })
            .collect();
        
        pairs.sort();
        if pairs.is_empty() {
            String::new()
        } else {
            format!("?{}", pairs.join("&"))
        }
    }

    pub async fn subscribe<F>(&self, callback: F)
    where
        F: Fn(&SearchParams) + Send + Sync + 'static,
    {
        let mut listeners = self.listeners.write().await;
        listeners.push(Arc::new(callback));
    }

    async fn notify_listeners(&self) {
        let listeners = self.listeners.read().await;
        let params = self.params.read().await;
        let snapshot = SearchParams {
            params: Arc::new(RwLock::new(params.clone())),
            listeners: Arc::new(RwLock::new(Vec::new())),
        };
        for listener in listeners.iter() {
            listener(&snapshot);
        }
    }

    pub async fn update_from_url(&self, url: &str) {
        let query = url.split('?').nth(1).unwrap_or("");
        let new_params = Self::parse_query(query);
        
        let mut params = self.params.write().await;
        *params = new_params;
        drop(params);
        
        self.notify_listeners().await;
    }
}

impl Default for SearchParams {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for SearchParams {
    fn clone(&self) -> Self {
        Self {
            params: Arc::clone(&self.params),
            listeners: Arc::new(RwLock::new(Vec::new())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_param_value_single() {
        let value = SearchParamValue::Single("hello".to_string());
        assert_eq!(value.as_str(), Some("hello"));
        assert_eq!(value.as_strings(), vec!["hello"]);
    }

    #[test]
    fn test_search_param_value_multiple() {
        let value = SearchParamValue::Multiple(vec!["a".to_string(), "b".to_string()]);
        assert_eq!(value.as_str(), Some("a"));
        assert_eq!(value.as_strings(), vec!["a", "b"]);
    }

    #[test]
    fn test_search_param_value_as_i64() {
        assert_eq!(SearchParamValue::Single("42".to_string()).as_i64(), Some(42));
        assert_eq!(SearchParamValue::Single("hello".to_string()).as_i64(), None);
    }

    #[test]
    fn test_search_param_value_as_bool() {
        assert_eq!(SearchParamValue::Single("true".to_string()).as_bool(), Some(true));
        assert_eq!(SearchParamValue::Single("1".to_string()).as_bool(), Some(true));
        assert_eq!(SearchParamValue::Single("false".to_string()).as_bool(), Some(false));
        assert_eq!(SearchParamValue::Single("hello".to_string()).as_bool(), None);
    }

    #[test]
    fn test_parse_query_empty() {
        let params = SearchParams::parse_query("");
        assert!(params.is_empty());
    }

    #[test]
    fn test_parse_query_single() {
        let params = SearchParams::parse_query("foo=bar");
        assert_eq!(params.get("foo").and_then(|v| v.as_str()), Some("bar"));
    }

    #[test]
    fn test_parse_query_multiple() {
        let params = SearchParams::parse_query("foo=bar&baz=qux");
        assert_eq!(params.get("foo").and_then(|v| v.as_str()), Some("bar"));
        assert_eq!(params.get("baz").and_then(|v| v.as_str()), Some("qux"));
    }

    #[test]
    fn test_parse_query_repeated() {
        let params = SearchParams::parse_query("foo=1&foo=2&foo=3");
        assert_eq!(params.get("foo").map(|v| v.as_strings()).unwrap(), vec!["1", "2", "3"]);
    }

    #[tokio::test]
    async fn test_search_params_new() {
        let params = SearchParams::new();
        assert!(params.get_all().await.is_empty());
    }

    #[tokio::test]
    async fn test_search_params_from_query_string() {
        let params = SearchParams::from_query_string("foo=bar&baz=qux");
        
        assert_eq!(params.get_str("foo").await, Some("bar".to_string()));
        assert_eq!(params.get_str("baz").await, Some("qux".to_string()));
    }

    #[tokio::test]
    async fn test_search_params_set() {
        let params = SearchParams::new();
        
        params.set("foo", "bar").await;
        
        assert_eq!(params.get_str("foo").await, Some("bar".to_string()));
    }

    #[tokio::test]
    async fn test_search_params_remove() {
        let params = SearchParams::new();
        
        params.set("foo", "bar").await;
        assert!(params.has("foo").await);
        
        params.remove("foo").await;
        assert!(!params.has("foo").await);
    }

    #[tokio::test]
    async fn test_search_params_clear() {
        let params = SearchParams::new();
        
        params.set("foo", "bar").await;
        params.set("baz", "qux").await;
        
        params.clear().await;
        
        assert!(params.get_all().await.is_empty());
    }

    #[tokio::test]
    async fn test_search_params_to_query_string() {
        let params = SearchParams::new();
        
        params.set("foo", "bar").await;
        params.set("baz", "qux").await;
        
        let query = params.to_query_string().await;
        assert!(query.contains("foo=bar"));
        assert!(query.contains("baz=qux"));
    }

    #[tokio::test]
    async fn test_search_params_update_from_url() {
        let params = SearchParams::new();
        
        params.update_from_url("/path?foo=bar&baz=qux").await;
        
        assert_eq!(params.get_str("foo").await, Some("bar".to_string()));
        assert_eq!(params.get_str("baz").await, Some("qux".to_string()));
    }

    #[tokio::test]
    async fn test_search_params_subscribe() {
        let params = SearchParams::new();
        
        let called = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let called_clone = called.clone();
        
        params.subscribe(move |_p| {
            called_clone.store(true, std::sync::atomic::Ordering::SeqCst);
        }).await;
        
        params.set("foo", "bar").await;
        
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        
        assert!(called.load(std::sync::atomic::Ordering::SeqCst));
    }
}
