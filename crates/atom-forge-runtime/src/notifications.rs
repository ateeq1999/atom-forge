//! Native OS Notifications API for Atom Forge

use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq)]
pub enum NotificationPriority {
    Low,
    Normal,
    Critical,
}

#[derive(Debug, Clone)]
pub struct NotificationOptions {
    pub title: String,
    pub body: String,
    pub icon: Option<String>,
    pub priority: NotificationPriority,
    pub silent: bool,
    pub timeout: Option<u32>,
}

impl NotificationOptions {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            icon: None,
            priority: NotificationPriority::Normal,
            silent: false,
            timeout: None,
        }
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn with_priority(mut self, priority: NotificationPriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn silent(mut self) -> Self {
        self.silent = true;
        self
    }

    pub fn with_timeout(mut self, seconds: u32) -> Self {
        self.timeout = Some(seconds);
        self
    }
}

#[derive(Debug, Clone)]
pub struct Notification {
    pub id: String,
    pub options: NotificationOptions,
    pub clicked: Arc<RwLock<bool>>,
}

impl Notification {
    pub fn new(id: impl Into<String>, options: NotificationOptions) -> Self {
        Self {
            id: id.into(),
            options,
            clicked: Arc::new(RwLock::new(false)),
        }
    }

    pub async fn mark_clicked(&self) {
        let mut clicked = self.clicked.write().await;
        *clicked = true;
    }

    pub async fn is_clicked(&self) -> bool {
        *self.clicked.read().await
    }
}

#[derive(Clone)]
pub struct NotificationManager {
    notifications: Arc<RwLock<Vec<Notification>>>,
    enabled: Arc<RwLock<bool>>,
}

impl NotificationManager {
    pub fn new() -> Self {
        Self {
            notifications: Arc::new(RwLock::new(Vec::new())),
            enabled: Arc::new(RwLock::new(true)),
        }
    }

    pub async fn show(&self, id: impl Into<String>, options: NotificationOptions) -> Notification {
        let notification = Notification::new(id, options);
        
        let mut notifications = self.notifications.write().await;
        notifications.push(notification.clone());
        
        notification
    }

    pub async fn get(&self, id: &str) -> Option<Notification> {
        let notifications = self.notifications.read().await;
        notifications.iter().find(|n| n.id == id).cloned()
    }

    pub async fn list(&self) -> Vec<Notification> {
        self.notifications.read().await.clone()
    }

    pub async fn clear(&self) {
        let mut notifications = self.notifications.write().await;
        notifications.clear();
    }

    pub async fn enable(&self) {
        let mut enabled = self.enabled.write().await;
        *enabled = true;
    }

    pub async fn disable(&self) {
        let mut enabled = self.enabled.write().await;
        *enabled = false;
    }

    pub async fn is_enabled(&self) -> bool {
        *self.enabled.read().await
    }
}

impl Default for NotificationManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notification_options_new() {
        let options = NotificationOptions::new("Title", "Body");
        assert_eq!(options.title, "Title");
        assert_eq!(options.body, "Body");
        assert_eq!(options.priority, NotificationPriority::Normal);
    }

    #[test]
    fn test_notification_options_with_icon() {
        let options = NotificationOptions::new("Title", "Body")
            .with_icon("app-icon");
        assert_eq!(options.icon, Some("app-icon".to_string()));
    }

    #[test]
    fn test_notification_options_with_priority() {
        let options = NotificationOptions::new("Title", "Body")
            .with_priority(NotificationPriority::Critical);
        assert_eq!(options.priority, NotificationPriority::Critical);
    }

    #[test]
    fn test_notification_options_silent() {
        let options = NotificationOptions::new("Title", "Body").silent();
        assert!(options.silent);
    }

    #[test]
    fn test_notification_options_with_timeout() {
        let options = NotificationOptions::new("Title", "Body").with_timeout(10);
        assert_eq!(options.timeout, Some(10));
    }

    #[tokio::test]
    async fn test_notification_manager_new() {
        let manager = NotificationManager::new();
        assert!(manager.list().await.is_empty());
    }

    #[tokio::test]
    async fn test_notification_manager_show() {
        let manager = NotificationManager::new();
        
        let notification = manager.show(
            "test-notification",
            NotificationOptions::new("Title", "Body")
        ).await;
        
        assert_eq!(notification.id, "test-notification");
        
        let list = manager.list().await;
        assert_eq!(list.len(), 1);
    }

    #[tokio::test]
    async fn test_notification_manager_get() {
        let manager = NotificationManager::new();
        
        manager.show("test", NotificationOptions::new("Title", "Body")).await;
        
        let found = manager.get("test").await;
        assert!(found.is_some());
        
        let not_found = manager.get("nonexistent").await;
        assert!(not_found.is_none());
    }

    #[tokio::test]
    async fn test_notification_manager_clear() {
        let manager = NotificationManager::new();
        
        manager.show("test1", NotificationOptions::new("Title", "Body")).await;
        manager.show("test2", NotificationOptions::new("Title", "Body")).await;
        
        assert_eq!(manager.list().await.len(), 2);
        
        manager.clear().await;
        
        assert!(manager.list().await.is_empty());
    }

    #[tokio::test]
    async fn test_notification_manager_enable_disable() {
        let manager = NotificationManager::new();
        
        assert!(manager.is_enabled().await);
        
        manager.disable().await;
        assert!(!manager.is_enabled().await);
        
        manager.enable().await;
        assert!(manager.is_enabled().await);
    }

    #[tokio::test]
    async fn test_notification_clicked() {
        let manager = NotificationManager::new();
        
        let notification = manager.show("test", NotificationOptions::new("Title", "Body")).await;
        
        assert!(!notification.is_clicked().await);
        
        notification.mark_clicked().await;
        
        assert!(notification.is_clicked().await);
    }
}
