//! WebSocket / IPC Bridge to child processes

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};

#[derive(Debug, Clone, PartialEq)]
pub enum IpcMessage {
    Ping,
    Pong,
    Request { id: String, method: String, params: serde_json::Value },
    Response { id: String, result: serde_json::Value },
    Error { id: String, code: i32, message: String },
    Event { event: String, data: serde_json::Value },
}

impl IpcMessage {
    pub fn new_request(method: impl Into<String>, params: serde_json::Value) -> Self {
        let id = uuid::Uuid::new_v4().to_string();
        Self::Request { id, method: method.into(), params }
    }

    pub fn new_response(id: impl Into<String>, result: serde_json::Value) -> Self {
        Self::Response { id: id.into(), result }
    }

    pub fn new_error(id: impl Into<String>, code: i32, message: impl Into<String>) -> Self {
        Self::Error { id: id.into(), code, message: message.into() }
    }

    pub fn new_event(event: impl Into<String>, data: serde_json::Value) -> Self {
        Self::Event { event: event.into(), data }
    }
}

#[derive(Clone)]
pub struct IpcChannel {
    pub name: String,
    sender: mpsc::Sender<IpcMessage>,
    receiver: Arc<RwLock<Option<mpsc::Receiver<IpcMessage>>>>,
}

impl IpcChannel {
    pub fn new(name: impl Into<String>) -> Self {
        let (sender, receiver) = mpsc::channel(100);
        Self {
            name: name.into(),
            sender,
            receiver: Arc::new(RwLock::new(Some(receiver))),
        }
    }

    pub async fn send(&self, message: IpcMessage) -> Result<(), String> {
        self.sender.send(message).await.map_err(|e| e.to_string())
    }

    pub async fn receive(&self) -> Option<IpcMessage> {
        let mut receiver = self.receiver.write().await;
        if let Some(ref mut rx) = *receiver {
            rx.recv().await
        } else {
            None
        }
    }

    pub async fn take_receiver(&self) -> Option<mpsc::Receiver<IpcMessage>> {
        self.receiver.write().await.take()
    }
}

#[derive(Clone)]
pub struct IpcBridge {
    channels: Arc<RwLock<HashMap<String, IpcChannel>>>,
    processes: Arc<RwLock<HashMap<String, IpcProcess>>>,
}

#[derive(Clone)]
pub struct IpcProcess {
    pub id: String,
    pub label: String,
    channel: IpcChannel,
}

impl IpcBridge {
    pub fn new() -> Self {
        Self {
            channels: Arc::new(RwLock::new(HashMap::new())),
            processes: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn create_channel(&self, name: impl Into<String> + Clone) -> IpcChannel {
        let channel = IpcChannel::new(name.clone());
        let mut channels = self.channels.write().await;
        channels.insert(name.into(), channel.clone());
        channel
    }

    pub async fn get_channel(&self, name: &str) -> Option<IpcChannel> {
        let channels = self.channels.read().await;
        channels.get(name).cloned()
    }

    pub async fn remove_channel(&self, name: &str) {
        let mut channels = self.channels.write().await;
        channels.remove(name);
    }

    pub async fn list_channels(&self) -> Vec<String> {
        let channels = self.channels.read().await;
        channels.keys().cloned().collect()
    }

    pub async fn connect_process(&self, id: impl Into<String>, label: impl Into<String>) -> IpcProcess {
        let id = id.into();
        let channel = self.create_channel(&id).await;
        let process = IpcProcess {
            id: id.clone(),
            label: label.into(),
            channel,
        };
        
        let mut processes = self.processes.write().await;
        processes.insert(id, process.clone());
        
        process
    }

    pub async fn disconnect_process(&self, id: &str) {
        let mut processes = self.processes.write().await;
        processes.remove(id);
        self.remove_channel(id).await;
    }

    pub async fn get_process(&self, id: &str) -> Option<IpcProcess> {
        let processes = self.processes.read().await;
        processes.get(id).cloned()
    }

    pub async fn list_processes(&self) -> Vec<IpcProcess> {
        let processes = self.processes.read().await;
        processes.values().cloned().collect()
    }

    pub async fn send_to_process(&self, process_id: &str, message: IpcMessage) -> Result<(), String> {
        let channel = self.get_channel(process_id).await
            .ok_or_else(|| "Channel not found".to_string())?;
        channel.send(message).await
    }

    pub async fn broadcast(&self, message: IpcMessage) {
        let channels = self.channels.read().await;
        for channel in channels.values() {
            let _ = channel.send(message.clone()).await;
        }
    }
}

impl Default for IpcBridge {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ipc_message_new_request() {
        let msg = IpcMessage::new_request("test_method", serde_json::json!({"key": "value"}));
        match msg {
            IpcMessage::Request { id, method, params } => {
                assert!(!id.is_empty());
                assert_eq!(method, "test_method");
                assert_eq!(params["key"], "value");
            }
            _ => panic!("Expected Request variant"),
        }
    }

    #[test]
    fn test_ipc_message_new_response() {
        let msg = IpcMessage::new_response("test-id", serde_json::json!({"result": "ok"}));
        match msg {
            IpcMessage::Response { id, result } => {
                assert_eq!(id, "test-id");
                assert_eq!(result["result"], "ok");
            }
            _ => panic!("Expected Response variant"),
        }
    }

    #[test]
    fn test_ipc_message_new_error() {
        let msg = IpcMessage::new_error("test-id", 404, "Not found");
        match msg {
            IpcMessage::Error { id, code, message } => {
                assert_eq!(id, "test-id");
                assert_eq!(code, 404);
                assert_eq!(message, "Not found");
            }
            _ => panic!("Expected Error variant"),
        }
    }

    #[test]
    fn test_ipc_message_new_event() {
        let msg = IpcMessage::new_event("user_joined", serde_json::json!({"user": "john"}));
        match msg {
            IpcMessage::Event { event, data } => {
                assert_eq!(event, "user_joined");
                assert_eq!(data["user"], "john");
            }
            _ => panic!("Expected Event variant"),
        }
    }

    #[tokio::test]
    async fn test_ipc_channel_new() {
        let channel = IpcChannel::new("test-channel");
        assert_eq!(channel.name, "test-channel");
    }

    #[tokio::test]
    async fn test_ipc_channel_send_receive() {
        let channel = IpcChannel::new("test-channel");
        let message = IpcMessage::new_event("test", serde_json::json!({}));
        
        channel.send(message.clone()).await.unwrap();
        
        let received = channel.receive().await;
        assert!(received.is_some());
    }

    #[tokio::test]
    async fn test_ipc_bridge_new() {
        let bridge = IpcBridge::new();
        assert!(bridge.list_channels().await.is_empty());
    }

    #[tokio::test]
    async fn test_ipc_bridge_create_channel() {
        let bridge = IpcBridge::new();
        let channel = bridge.create_channel("my-channel").await;
        assert_eq!(channel.name, "my-channel");
        
        let channels = bridge.list_channels().await;
        assert_eq!(channels.len(), 1);
        assert_eq!(channels[0], "my-channel");
    }

    #[tokio::test]
    async fn test_ipc_bridge_get_channel() {
        let bridge = IpcBridge::new();
        bridge.create_channel("my-channel").await;
        
        let channel = bridge.get_channel("my-channel").await;
        assert!(channel.is_some());
        
        let not_found = bridge.get_channel("nonexistent").await;
        assert!(not_found.is_none());
    }

    #[tokio::test]
    async fn test_ipc_bridge_remove_channel() {
        let bridge = IpcBridge::new();
        bridge.create_channel("my-channel").await;
        
        bridge.remove_channel("my-channel").await;
        
        let channels = bridge.list_channels().await;
        assert!(channels.is_empty());
    }

    #[tokio::test]
    async fn test_ipc_bridge_connect_process() {
        let bridge = IpcBridge::new();
        let process = bridge.connect_process("proc-1", "Test Process").await;
        
        assert_eq!(process.id, "proc-1");
        assert_eq!(process.label, "Test Process");
        
        let processes = bridge.list_processes().await;
        assert_eq!(processes.len(), 1);
    }

    #[tokio::test]
    async fn test_ipc_bridge_disconnect_process() {
        let bridge = IpcBridge::new();
        bridge.connect_process("proc-1", "Test Process").await;
        
        bridge.disconnect_process("proc-1").await;
        
        let processes = bridge.list_processes().await;
        assert!(processes.is_empty());
    }

    #[tokio::test]
    async fn test_ipc_bridge_send_to_process() {
        let bridge = IpcBridge::new();
        bridge.connect_process("proc-1", "Test Process").await;
        
        let result = bridge.send_to_process(
            "proc-1",
            IpcMessage::new_event("test", serde_json::json!({}))
        ).await;
        
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_ipc_bridge_send_to_nonexistent_process() {
        let bridge = IpcBridge::new();
        
        let result = bridge.send_to_process(
            "nonexistent",
            IpcMessage::new_event("test", serde_json::json!({}))
        ).await;
        
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_ipc_bridge_broadcast() {
        let bridge = IpcBridge::new();
        bridge.create_channel("ch-1").await;
        bridge.create_channel("ch-2").await;
        
        let message = IpcMessage::new_event("broadcast", serde_json::json!({}));
        bridge.broadcast(message).await;
    }
}
