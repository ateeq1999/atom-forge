//! Computed Properties for Store Layer
//! Provides derived state that automatically updates when dependencies change

use std::sync::Arc;
use tokio::sync::RwLock;

pub struct ComputedProperty<T, R> {
    name: String,
    compute_fn: Arc<dyn Fn(&T) -> R + Send + Sync>,
    value: Arc<RwLock<Option<R>>>,
    dependencies: Vec<String>,
}

impl<T, R: Clone> ComputedProperty<T, R> {
    pub fn new(name: impl Into<String>, compute_fn: impl Fn(&T) -> R + Send + Sync + 'static) -> Self {
        Self {
            name: name.into(),
            compute_fn: Arc::new(compute_fn),
            value: Arc::new(RwLock::new(None)),
            dependencies: Vec::new(),
        }
    }

    pub fn with_dependency(mut self, field: impl Into<String>) -> Self {
        self.dependencies.push(field.into());
        self
    }

    pub fn dependencies(&self) -> &[String] {
        &self.dependencies
    }

    pub async fn compute(&self, state: &T) -> R {
        let compute_fn = self.compute_fn.as_ref();
        let result = compute_fn(state);
        let mut value = self.value.write().await;
        *value = Some(result.clone());
        result
    }

    pub async fn get(&self) -> Option<R> {
        self.value.read().await.clone()
    }

    pub async fn invalidate(&self) {
        let mut value = self.value.write().await;
        *value = None;
    }
}

impl<T, R: Clone> Clone for ComputedProperty<T, R> {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            compute_fn: Arc::clone(&self.compute_fn),
            value: Arc::clone(&self.value),
            dependencies: self.dependencies.clone(),
        }
    }
}

pub struct ComputedRegistry<T: Clone> {
    computed: Vec<(String, Vec<String>)>,
    _phantom: std::marker::PhantomData<T>,
}

impl<T: Clone> ComputedRegistry<T> {
    pub fn new() -> Self {
        Self {
            computed: Vec::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn register(&mut self, name: impl Into<String>, dependencies: Vec<String>) {
        self.computed.push((name.into(), dependencies));
    }

    pub fn get(&self, name: &str) -> Option<Vec<String>> {
        self.computed.iter()
            .find(|(n, _)| n == name)
            .map(|(_, deps)| deps.clone())
    }

    pub fn list(&self) -> Vec<String> {
        self.computed.iter().map(|(n, _)| n.clone()).collect()
    }
}

impl<T: Clone> Default for ComputedRegistry<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Default)]
    struct TestState {
        count: i32,
        name: String,
    }

    #[test]
    fn test_computed_property_new() {
        let computed = ComputedProperty::new("double", |state: &TestState| state.count * 2);
        assert_eq!(computed.name, "double");
    }

    #[test]
    fn test_computed_property_with_dependency() {
        let computed = ComputedProperty::new("double", |state: &TestState| state.count * 2)
            .with_dependency("count");
        
        assert_eq!(computed.dependencies(), vec!["count"]);
    }

    #[tokio::test]
    async fn test_computed_property_compute() {
        let state = TestState {
            count: 5,
            name: "test".to_string(),
        };
        
        let computed = ComputedProperty::new("double", |s: &TestState| s.count * 2);
        let result = computed.compute(&state).await;
        
        assert_eq!(result, 10);
    }

    #[tokio::test]
    async fn test_computed_property_get() {
        let state = TestState {
            count: 5,
            name: "test".to_string(),
        };
        
        let computed = ComputedProperty::new("double", |s: &TestState| s.count * 2);
        
        assert!(computed.get().await.is_none());
        
        computed.compute(&state).await;
        
        assert_eq!(computed.get().await, Some(10));
    }

    #[tokio::test]
    async fn test_computed_property_invalidate() {
        let state = TestState {
            count: 5,
            name: "test".to_string(),
        };
        
        let computed = ComputedProperty::new("double", |s: &TestState| s.count * 2);
        computed.compute(&state).await;
        
        assert!(computed.get().await.is_some());
        
        computed.invalidate().await;
        
        assert!(computed.get().await.is_none());
    }

    #[tokio::test]
    async fn test_computed_registry_new() {
        let registry: ComputedRegistry<TestState> = ComputedRegistry::new();
        assert!(registry.list().is_empty());
    }

    #[tokio::test]
    async fn test_computed_registry_register() {
        let mut registry: ComputedRegistry<TestState> = ComputedRegistry::new();
        
        registry.register("double", vec!["count".to_string()]);
        
        assert_eq!(registry.list().len(), 1);
        assert!(registry.get("double").is_some());
    }

    #[tokio::test]
    async fn test_computed_registry_get() {
        let mut registry: ComputedRegistry<TestState> = ComputedRegistry::new();
        
        registry.register("double", vec!["count".to_string()]);
        
        let found = registry.get("double");
        assert!(found.is_some());
        
        let not_found = registry.get("nonexistent");
        assert!(not_found.is_none());
    }

    #[tokio::test]
    async fn test_computed_registry_get_dependencies() {
        let mut registry: ComputedRegistry<TestState> = ComputedRegistry::new();
        
        registry.register("full_name", vec!["name".to_string()]);
        
        let deps = registry.get("full_name");
        assert_eq!(deps, Some(vec!["name".to_string()]));
    }

    #[tokio::test]
    async fn test_computed_multiple_dependencies() {
        let state = TestState {
            count: 5,
            name: "test".to_string(),
        };
        
        let computed = ComputedProperty::new("description", |s: &TestState| {
            format!("{}: {}", s.name, s.count)
        })
        .with_dependency("count")
        .with_dependency("name");
        
        assert_eq!(computed.dependencies().len(), 2);
        
        let result = computed.compute(&state).await;
        assert_eq!(result, "test: 5");
    }
}
