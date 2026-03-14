//! Lifecycle Hooks - mount, update, unmount management

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub enum LifecycleEvent {
    Mount { screen: String },
    Update { screen: String, deps: Vec<String> },
    Unmount { screen: String },
}

pub struct LifecycleHook {
    pub id: String,
    pub event: LifecycleEventType,
    pub callback: Arc<dyn Fn() + Send + Sync>,
}

#[derive(Debug, Clone)]
pub enum LifecycleEventType {
    Mount,
    Update { dependencies: Vec<String> },
    Unmount,
}

pub struct LifecycleManager {
    hooks: HashMap<String, Vec<LifecycleHook>>,
    mounted_screens: Vec<String>,
    cleanup_handlers: HashMap<String, Vec<Arc<dyn Fn() + Send + Sync>>>,
}

impl LifecycleManager {
    pub fn new() -> Self {
        Self {
            hooks: HashMap::new(),
            mounted_screens: Vec::new(),
            cleanup_handlers: HashMap::new(),
        }
    }

    pub fn register_hook(&mut self, screen: &str, hook: LifecycleHook) {
        self.hooks
            .entry(screen.to_string())
            .or_insert_with(Vec::new)
            .push(hook);
    }

    pub fn mount(&mut self, screen: &str) {
        if !self.mounted_screens.contains(&screen.to_string()) {
            self.mounted_screens.push(screen.to_string());

            if let Some(hooks) = self.hooks.get(screen) {
                for hook in hooks {
                    if matches!(hook.event, LifecycleEventType::Mount) {
                        (hook.callback)();
                    }
                }
            }
        }
    }

    pub fn update(&mut self, screen: &str, changed_deps: Vec<String>) {
        if let Some(hooks) = self.hooks.get(screen) {
            for hook in hooks {
                if let LifecycleEventType::Update { dependencies } = &hook.event {
                    if dependencies.iter().any(|d| changed_deps.contains(d)) {
                        (hook.callback)();
                    }
                }
            }
        }
    }

    pub fn unmount(&mut self, screen: &str) {
        if let Some(index) = self.mounted_screens.iter().position(|s| s == screen) {
            self.mounted_screens.remove(index);

            if let Some(hooks) = self.hooks.get(screen) {
                for hook in hooks {
                    if matches!(hook.event, LifecycleEventType::Unmount) {
                        (hook.callback)();
                    }
                }
            }

            if let Some(cleanups) = self.cleanup_handlers.get(screen) {
                for cleanup in cleanups {
                    cleanup();
                }
            }
        }
    }

    pub fn register_cleanup(&mut self, screen: &str, cleanup: impl Fn() + Send + Sync + 'static) {
        self.cleanup_handlers
            .entry(screen.to_string())
            .or_insert_with(Vec::new)
            .push(Arc::new(cleanup));
    }

    pub fn is_mounted(&self, screen: &str) -> bool {
        self.mounted_screens.contains(&screen.to_string())
    }

    pub fn mounted_screens(&self) -> &[String] {
        &self.mounted_screens
    }

    pub fn trigger_mount(&mut self, screen: &str) -> Result<(), String> {
        if !self.mounted_screens.contains(&screen.to_string()) {
            self.mount(screen);
            Ok(())
        } else {
            Err(format!("Screen '{}' is already mounted", screen))
        }
    }

    pub fn trigger_unmount(&mut self, screen: &str) -> Result<(), String> {
        if self.mounted_screens.contains(&screen.to_string()) {
            self.unmount(screen);
            Ok(())
        } else {
            Err(format!("Screen '{}' is not mounted", screen))
        }
    }
}

impl Default for LifecycleManager {
    fn default() -> Self {
        Self::new()
    }
}

#[macro_export]
macro_rules! forge_loader {
    ($name:ident, $params:ty) => {
        #[::tokio::main]
        pub async fn $name(_params: $params) -> Result<(), String> {
            todo!("Implement loader");
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lifecycle_mount_unmount() {
        let mut manager = LifecycleManager::new();

        let mounted = manager.is_mounted("home");
        assert!(!mounted);

        manager.mount("home");
        let mounted = manager.is_mounted("home");
        assert!(mounted);

        manager.unmount("home");
        let mounted = manager.is_mounted("home");
        assert!(!mounted);
    }

    #[test]
    fn test_lifecycle_update() {
        let mut manager = LifecycleManager::new();

        let update_called = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let update_called_clone = update_called.clone();

        manager.register_hook(
            "home",
            LifecycleHook {
                id: "update_hook".to_string(),
                event: LifecycleEventType::Update {
                    dependencies: vec!["user_id".to_string()],
                },
                callback: Arc::new(move || {
                    update_called_clone.store(true, std::sync::atomic::Ordering::SeqCst);
                }),
            },
        );

        manager.mount("home");
        manager.update("home", vec!["user_id".to_string()]);

        assert!(update_called.load(std::sync::atomic::Ordering::SeqCst));
    }
}
