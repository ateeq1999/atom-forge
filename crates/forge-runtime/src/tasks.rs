//! Background Tasks - Long-running background work

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub enum TaskStatus {
    Idle,
    Running,
    Completed,
    Error,
    Cancelled,
    Paused,
}

#[derive(Debug, Clone)]
pub struct Task<T = ()> {
    pub id: String,
    pub name: String,
    pub status: TaskStatus,
    pub progress: f32,
    pub message: String,
    pub result: Option<T>,
    pub error: Option<String>,
}

impl<T> Task<T> {
    pub fn new(name: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
            status: TaskStatus::Idle,
            progress: 0.0,
            message: String::new(),
            result: None,
            error: None,
        }
    }

    pub fn set_progress(&mut self, progress: f32, message: &str) {
        self.progress = progress.clamp(0.0, 1.0);
        self.message = message.to_string();
    }

    pub fn complete(&mut self, result: T) {
        self.status = TaskStatus::Completed;
        self.progress = 1.0;
        self.result = Some(result);
    }

    pub fn fail(&mut self, error: &str) {
        self.status = TaskStatus::Error;
        self.error = Some(error.to_string());
    }

    pub fn cancel(&mut self) {
        self.status = TaskStatus::Cancelled;
    }

    pub fn pause(&mut self) {
        self.status = TaskStatus::Paused;
    }

    pub fn resume(&mut self) {
        self.status = TaskStatus::Running;
    }

    pub fn is_running(&self) -> bool {
        matches!(self.status, TaskStatus::Running)
    }
}

pub struct TaskQueue {
    tasks: Arc<RwLock<HashMap<String, Task>>>,
    max_concurrent: usize,
    cancellation_tokens: Arc<RwLock<HashMap<String, CancellationToken>>>,
}

#[derive(Clone)]
pub struct CancellationToken {
    cancelled: Arc<std::sync::atomic::AtomicBool>,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self {
            cancelled: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

impl Default for CancellationToken {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskQueue {
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
            max_concurrent,
            cancellation_tokens: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn spawn<F, R>(&self, name: &str, task_fn: F) -> String 
    where
        F: FnOnce(TaskProgressReporter) -> R + Send + 'static,
        R: Future<Output = Result<(), String>> + Send + 'static,
    {
        let task_id = uuid::Uuid::new_v4().to_string();
        let token = CancellationToken::new();
        
        let reporter = TaskProgressReporter {
            task_id: task_id.clone(),
            token: token.clone(),
        };
        
        let tasks = Arc::clone(&self.tasks);
        let tokens = Arc::clone(&self.cancellation_tokens);
        
        {
            let mut t = tasks.write().await;
            let mut task = Task::new(name);
            task.status = TaskStatus::Running;
            t.insert(task_id.clone(), task);
        }
        
        {
            let mut t = tokens.write().await;
            t.insert(task_id.clone(), token);
        }
        
        let task_id_for_spawn = task_id.clone();
        tokio::spawn(async move {
            let result = task_fn(reporter).await;
            
            let mut tasks = tasks.write().await;
            if let Some(task) = tasks.get_mut(&task_id_for_spawn) {
                match result {
                    Ok(()) => task.complete(()),
                    Err(e) => task.fail(&e),
                }
            }
            
            let mut tokens = tokens.write().await;
            tokens.remove(&task_id_for_spawn);
        });
        
        task_id
    }

    pub async fn get_task(&self, id: &str) -> Option<Task> {
        let tasks = self.tasks.read().await;
        tasks.get(id).cloned()
    }

    pub async fn list_tasks(&self) -> Vec<Task> {
        let tasks = self.tasks.read().await;
        tasks.values().cloned().collect()
    }

    pub async fn cancel(&self, id: &str) -> bool {
        let tokens = self.cancellation_tokens.read().await;
        if let Some(token) = tokens.get(id) {
            token.cancel();
            
            let mut tasks = self.tasks.write().await;
            if let Some(task) = tasks.get_mut(id) {
                task.cancel();
            }
            true
        } else {
            false
        }
    }

    pub async fn pause(&self, id: &str) -> bool {
        let mut tasks = self.tasks.write().await;
        if let Some(task) = tasks.get_mut(id) {
            task.pause();
            true
        } else {
            false
        }
    }

    pub async fn resume(&self, id: &str) -> bool {
        let mut tasks = self.tasks.write().await;
        if let Some(task) = tasks.get_mut(id) {
            task.resume();
            true
        } else {
            false
        }
    }

    pub async fn running_count(&self) -> usize {
        let tasks = self.tasks.read().await;
        tasks.values().filter(|t| t.is_running()).count()
    }
}

pub struct TaskProgressReporter {
    task_id: String,
    token: CancellationToken,
}

impl TaskProgressReporter {
    pub fn report_progress(&self, progress: f32, message: &str) {
        // In a real implementation, this would update the task
        tracing::debug!("Task {} progress: {}% - {}", self.task_id, progress * 100.0, message);
    }

    pub fn is_cancelled(&self) -> bool {
        self.token.is_cancelled()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        let task: Task = Task::new("test_task");
        assert_eq!(task.name, "test_task");
        assert_eq!(task.status, TaskStatus::Idle);
        assert_eq!(task.progress, 0.0);
    }

    #[test]
    fn test_task_set_progress() {
        let mut task: Task = Task::new("test");
        task.set_progress(0.5, "Halfway done");
        assert_eq!(task.progress, 0.5);
        assert_eq!(task.message, "Halfway done");
    }

    #[test]
    fn test_task_progress_clamped() {
        let mut task: Task = Task::new("test");
        task.set_progress(1.5, "Too high");
        assert_eq!(task.progress, 1.0);
        
        task.set_progress(-0.5, "Negative");
        assert_eq!(task.progress, 0.0);
    }

    #[test]
    fn test_task_complete() {
        let mut task: Task<()> = Task::new("test");
        task.complete(());
        assert_eq!(task.status, TaskStatus::Completed);
        assert_eq!(task.progress, 1.0);
        assert_eq!(task.result, Some(()));
    }

    #[test]
    fn test_task_fail() {
        let mut task: Task<()> = Task::new("test");
        task.fail("Something went wrong");
        assert_eq!(task.status, TaskStatus::Error);
        assert_eq!(task.error, Some("Something went wrong".to_string()));
    }

    #[test]
    fn test_task_cancel() {
        let mut task: Task = Task::new("test");
        task.cancel();
        assert_eq!(task.status, TaskStatus::Cancelled);
    }

    #[test]
    fn test_task_pause_resume() {
        let mut task: Task = Task::new("test");
        task.pause();
        assert_eq!(task.status, TaskStatus::Paused);
        
        task.resume();
        assert_eq!(task.status, TaskStatus::Running);
    }

    #[test]
    fn test_task_is_running() {
        let mut task: Task = Task::new("test");
        assert!(!task.is_running());
        
        task.status = TaskStatus::Running;
        assert!(task.is_running());
    }

    #[test]
    fn test_cancellation_token() {
        let token = CancellationToken::new();
        assert!(!token.is_cancelled());
        
        token.cancel();
        assert!(token.is_cancelled());
    }

    #[tokio::test]
    async fn test_task_queue_creation() {
        let queue = TaskQueue::new(3);
        assert_eq!(queue.running_count().await, 0);
    }

    #[tokio::test]
    async fn test_task_queue_spawn() {
        let queue = TaskQueue::new(3);
        
        let task_id = queue.spawn("test_task", |_reporter| async {
            Ok(())
        }).await;
        
        assert!(!task_id.is_empty());
    }

    #[tokio::test]
    async fn test_task_queue_get_task() {
        let queue = TaskQueue::new(3);
        
        let task_id = queue.spawn("test_task", |_reporter| async move {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            Ok(())
        }).await;
        
        let task = queue.get_task(&task_id).await;
        assert!(task.is_some());
        assert_eq!(task.unwrap().name, "test_task");
    }

    #[tokio::test]
    async fn test_task_queue_list_tasks() {
        let queue = TaskQueue::new(3);
        
        queue.spawn("task1", |_r| async move { Ok(()) }).await;
        queue.spawn("task2", |_r| async move { Ok(()) }).await;
        
        let tasks = queue.list_tasks().await;
        assert_eq!(tasks.len(), 2);
    }

    #[tokio::test]
    async fn test_task_queue_cancel() {
        let queue = TaskQueue::new(3);
        
        let task_id = queue.spawn("cancellable_task", |reporter| async move {
            while !reporter.is_cancelled() {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
            Ok(())
        }).await;
        
        let cancelled = queue.cancel(&task_id).await;
        assert!(cancelled);
        
        let task = queue.get_task(&task_id).await.unwrap();
        assert_eq!(task.status, TaskStatus::Cancelled);
    }

    #[tokio::test]
    async fn test_task_queue_pause_resume() {
        let queue = TaskQueue::new(3);
        
        let task_id = queue.spawn("pausable_task", |_r| async move { Ok(()) }).await;
        
        queue.pause(&task_id).await;
        let task = queue.get_task(&task_id).await.unwrap();
        assert_eq!(task.status, TaskStatus::Paused);
        
        queue.resume(&task_id).await;
        let task = queue.get_task(&task_id).await.unwrap();
        assert_eq!(task.status, TaskStatus::Running);
    }
}

pub mod exports {
    pub use super::{Task, TaskQueue, TaskStatus, TaskProgressReporter, CancellationToken};
}
