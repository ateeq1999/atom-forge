//! Offline Support and Sync Queue

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mutation {
    pub id: String,
    pub name: String,
    pub variables: serde_json::Value,
    pub optimistic_data: Option<serde_json::Value>,
    pub timestamp: u64,
    pub retry_count: u32,
}

impl Mutation {
    pub fn new(name: &str, variables: serde_json::Value) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
            variables,
            optimistic_data: None,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            retry_count: 0,
        }
    }

    pub fn with_optimistic(mut self, data: serde_json::Value) -> Self {
        self.optimistic_data = Some(data);
        self
    }

    pub fn increment_retry(&mut self) {
        self.retry_count += 1;
    }
}

pub struct SyncQueue {
    queue: Arc<RwLock<VecDeque<Mutation>>>,
    max_size: usize,
    persistence: Option<QueuePersistence>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QueuePersistence {
    file_path: String,
}

impl SyncQueue {
    pub fn new(max_size: usize) -> Self {
        Self {
            queue: Arc::new(RwLock::new(VecDeque::new())),
            max_size,
            persistence: None,
        }
    }

    pub fn with_persistence(mut self, path: &str) -> Self {
        self.persistence = Some(QueuePersistence {
            file_path: path.to_string(),
        });
        self
    }

    pub async fn enqueue(&self, mutation: Mutation) -> Result<(), String> {
        let mut queue = self.queue.write().await;
        
        if queue.len() >= self.max_size {
            return Err("Queue is full".to_string());
        }
        
        queue.push_back(mutation);
        
        if let Some(persistence) = &self.persistence {
            self.persist_queue(&queue, &persistence.file_path).await?;
        }
        
        Ok(())
    }

    pub async fn dequeue(&self) -> Option<Mutation> {
        let mut queue = self.queue.write().await;
        let mutation = queue.pop_front();
        
        if let Some(persistence) = &self.persistence {
            if let Err(e) = self.persist_queue(&queue, &persistence.file_path).await {
                log::warn!("Failed to persist queue: {}", e);
            }
        }
        
        mutation
    }

    pub async fn peek(&self) -> Option<Mutation> {
        let queue = self.queue.read().await;
        queue.front().cloned()
    }

    pub async fn len(&self) -> usize {
        let queue = self.queue.read().await;
        queue.len()
    }

    pub async fn is_empty(&self) -> bool {
        let queue = self.queue.read().await;
        queue.is_empty()
    }

    pub async fn clear(&self) {
        let mut queue = self.queue.write().await;
        queue.clear();
        
        if let Some(persistence) = &self.persistence {
            let _ = std::fs::remove_file(&persistence.file_path);
        }
    }

    async fn persist_queue(&self, queue: &VecDeque<Mutation>, path: &str) -> Result<(), String> {
        let json = serde_json::to_string_pretty(queue)
            .map_err(|e| e.to_string())?;
        std::fs::write(path, json)
            .map_err(|e| e.to_string())
    }

    pub async fn load(&self) -> Result<(), String> {
        if let Some(persistence) = &self.persistence {
            if std::path::Path::new(&persistence.file_path).exists() {
                let content = std::fs::read_to_string(&persistence.file_path)
                    .map_err(|e| e.to_string())?;
                let mutations: VecDeque<Mutation> = serde_json::from_str(&content)
                    .map_err(|e| e.to_string())?;
                
                let mut queue = self.queue.write().await;
                *queue = mutations;
            }
        }
        Ok(())
    }
}

pub struct ConflictResolver {
    policy: ConflictPolicy,
}

#[derive(Debug, Clone)]
pub enum ConflictPolicy {
    LastWriteWins,
    FirstWriteWins,
    Manual,
    Custom(Box<dyn Fn(serde_json::Value, serde_json::Value) -> serde_json::Value + Send + Sync>),
}

impl ConflictResolver {
    pub fn new(policy: ConflictPolicy) -> Self {
        Self { policy }
    }

    pub fn resolve(&self, local: serde_json::Value, remote: serde_json::Value) -> serde_json::Value {
        match &self.policy {
            ConflictPolicy::LastWriteWins => remote,
            ConflictPolicy::FirstWriteWins => local,
            ConflictPolicy::Manual => remote,
            ConflictPolicy::Custom(handler) => handler(local, remote),
        }
    }
}

pub struct NetworkStatus {
    is_online: bool,
    connection_type: ConnectionType,
}

#[derive(Debug, Clone)]
pub enum ConnectionType {
    Wifi,
    Cellular,
    Ethernet,
    Unknown,
}

impl NetworkStatus {
    pub fn online() -> Self {
        Self {
            is_online: true,
            connection_type: ConnectionType::Unknown,
        }
    }

    pub fn offline() -> Self {
        Self {
            is_online: false,
            connection_type: ConnectionType::Unknown,
        }
    }

    pub fn is_online(&self) -> bool {
        self.is_online
    }
}

pub struct OfflineManager {
    sync_queue: SyncQueue,
    conflict_resolver: ConflictResolver,
    network_status: Arc<RwLock<NetworkStatus>>,
    sync_callbacks: Vec<Box<dyn Fn() + Send + Sync>>,
}

impl OfflineManager {
    pub fn new() -> Self {
        Self {
            sync_queue: SyncQueue::new(1000),
            conflict_resolver: ConflictResolver::new(ConflictPolicy::LastWriteWins),
            network_status: Arc::new(RwLock::new(NetworkStatus::online())),
            sync_callbacks: Vec::new(),
        }
    }

    pub fn on_sync(mut self, callback: impl Fn() + Send + Sync + 'static) -> Self {
        self.sync_callbacks.push(Box::new(callback));
        self
    }

    pub async fn queue_mutation(&self, mutation: Mutation) -> Result<(), String> {
        self.sync_queue.enqueue(mutation).await
    }

    pub async fn process_queue(&self) -> Result<usize, String> {
        let mut processed = 0;
        
        while let Some(mutation) = self.sync_queue.dequeue().await {
            processed += 1;
            log::info!("Processing mutation: {}", mutation.name);
        }
        
        Ok(processed)
    }

    pub async fn set_online(&self, online: bool) {
        let mut status = self.network_status.write().await;
        status.is_online = online;
        
        if online {
            for callback in &self.sync_callbacks {
                callback();
            }
        }
    }

    pub async fn is_online(&self) -> bool {
        self.network_status.read().await.is_online()
    }
}

impl Default for OfflineManager {
    fn default() -> Self {
        Self::new()
    }
}
