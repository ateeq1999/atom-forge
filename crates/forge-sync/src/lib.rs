//! forge-sync — Offline sync queue and conflict resolution for Atom Forge
//!
//! Provides `SyncQueue`, `OfflineManager`, `ConflictResolver`, and related
//! types for queuing mutations while offline and replaying them when reconnected.

pub mod config;
pub mod offline;

pub use config::{parse_sync_config, parse_sync_config_from_forge_toml, SyncConfig, SyncConflictPolicy};
pub use offline::{
    ConflictPolicy, ConflictResolver, ConnectionStatus, Mutation, OfflineManager, SyncQueue,
};
