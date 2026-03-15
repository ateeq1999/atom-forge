//! `[sync]` section of `forge.toml` — config parsing for offline sync.
//!
//! Example `forge.toml` section:
//!
//! ```toml
//! [sync]
//! enabled         = true
//! endpoint        = "https://api.example.com/sync"
//! poll_interval_secs = 30
//! max_queue_size  = 500
//! conflict_policy = "last-write-wins"   # "last-write-wins" | "first-write-wins" | "manual"
//! persist_queue   = true
//! queue_file      = ".forge/sync-queue.json"
//! retry_limit     = 5
//! retry_delay_secs = 2
//! ```

use serde::{Deserialize, Serialize};

/// Sync-conflict resolution strategy as a serialisable string token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncConflictPolicy {
    LastWriteWins,
    FirstWriteWins,
    Manual,
}

impl Default for SyncConflictPolicy {
    fn default() -> Self {
        Self::LastWriteWins
    }
}

impl std::fmt::Display for SyncConflictPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LastWriteWins => write!(f, "last-write-wins"),
            Self::FirstWriteWins => write!(f, "first-write-wins"),
            Self::Manual => write!(f, "manual"),
        }
    }
}

/// Parsed `[sync]` section from `forge.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SyncConfig {
    /// Whether offline sync is enabled at all.
    pub enabled: bool,
    /// Remote endpoint that receives replayed mutations.
    pub endpoint: Option<String>,
    /// How often (seconds) to poll for new server data when online.
    pub poll_interval_secs: u64,
    /// Maximum number of mutations to hold in the queue before rejecting new ones.
    pub max_queue_size: usize,
    /// Strategy for resolving conflicts between local optimistic data and server data.
    pub conflict_policy: SyncConflictPolicy,
    /// Persist the queue to disk so it survives app restarts.
    pub persist_queue: bool,
    /// File path for queue persistence (only used when `persist_queue = true`).
    pub queue_file: String,
    /// Maximum number of automatic retry attempts per mutation.
    pub retry_limit: u32,
    /// Seconds to wait between retry attempts.
    pub retry_delay_secs: u64,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint: None,
            poll_interval_secs: 30,
            max_queue_size: 1000,
            conflict_policy: SyncConflictPolicy::default(),
            persist_queue: false,
            queue_file: ".forge/sync-queue.json".to_string(),
            retry_limit: 3,
            retry_delay_secs: 5,
        }
    }
}

/// Parse a `[sync]` TOML table string (just the section body, not the full file).
///
/// # Example
/// ```rust
/// let toml = r#"
///     enabled = true
///     endpoint = "https://api.example.com/sync"
///     poll_interval_secs = 60
/// "#;
/// let cfg = forge_sync::config::parse_sync_config(toml).unwrap();
/// assert!(cfg.enabled);
/// ```
pub fn parse_sync_config(toml_str: &str) -> Result<SyncConfig, String> {
    toml::from_str(toml_str).map_err(|e| e.to_string())
}

/// Extract the `[sync]` section from a complete `forge.toml` string and parse it.
///
/// Returns `SyncConfig::default()` if no `[sync]` section is present.
pub fn parse_sync_config_from_forge_toml(forge_toml: &str) -> Result<SyncConfig, String> {
    // Parse the whole document as a generic TOML value, then drill into [sync].
    let doc: toml::Value = toml::from_str(forge_toml).map_err(|e| e.to_string())?;

    if let Some(sync_table) = doc.get("sync") {
        let sync_toml = toml::to_string(sync_table).map_err(|e| e.to_string())?;
        parse_sync_config(&sync_toml)
    } else {
        Ok(SyncConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let cfg = SyncConfig::default();
        assert!(!cfg.enabled);
        assert_eq!(cfg.poll_interval_secs, 30);
        assert_eq!(cfg.max_queue_size, 1000);
        assert_eq!(cfg.conflict_policy, SyncConflictPolicy::LastWriteWins);
        assert!(!cfg.persist_queue);
    }

    #[test]
    fn test_parse_minimal() {
        let toml = r#"enabled = true"#;
        let cfg = parse_sync_config(toml).unwrap();
        assert!(cfg.enabled);
        // Defaults preserved for everything else.
        assert_eq!(cfg.poll_interval_secs, 30);
    }

    #[test]
    fn test_parse_full() {
        let toml = r#"
            enabled = true
            endpoint = "https://api.example.com/sync"
            poll_interval_secs = 60
            max_queue_size = 500
            conflict_policy = "first-write-wins"
            persist_queue = true
            queue_file = "/tmp/queue.json"
            retry_limit = 5
            retry_delay_secs = 10
        "#;
        let cfg = parse_sync_config(toml).unwrap();
        assert!(cfg.enabled);
        assert_eq!(cfg.endpoint.unwrap(), "https://api.example.com/sync");
        assert_eq!(cfg.poll_interval_secs, 60);
        assert_eq!(cfg.max_queue_size, 500);
        assert_eq!(cfg.conflict_policy, SyncConflictPolicy::FirstWriteWins);
        assert!(cfg.persist_queue);
        assert_eq!(cfg.queue_file, "/tmp/queue.json");
        assert_eq!(cfg.retry_limit, 5);
        assert_eq!(cfg.retry_delay_secs, 10);
    }

    #[test]
    fn test_parse_conflict_policy_manual() {
        let toml = r#"conflict_policy = "manual""#;
        let cfg = parse_sync_config(toml).unwrap();
        assert_eq!(cfg.conflict_policy, SyncConflictPolicy::Manual);
    }

    #[test]
    fn test_parse_from_full_forge_toml() {
        let forge_toml = r#"
            [app]
            name = "my-app"
            version = "1.0.0"

            [window]
            width = 1200
            height = 800

            [sync]
            enabled = true
            endpoint = "https://example.com/sync"
            poll_interval_secs = 45
        "#;
        let cfg = parse_sync_config_from_forge_toml(forge_toml).unwrap();
        assert!(cfg.enabled);
        assert_eq!(cfg.poll_interval_secs, 45);
    }

    #[test]
    fn test_parse_from_forge_toml_no_sync_section() {
        let forge_toml = r#"
            [app]
            name = "my-app"
        "#;
        let cfg = parse_sync_config_from_forge_toml(forge_toml).unwrap();
        // Returns defaults when no [sync] section present.
        assert!(!cfg.enabled);
    }

    #[test]
    fn test_conflict_policy_display() {
        assert_eq!(SyncConflictPolicy::LastWriteWins.to_string(), "last-write-wins");
        assert_eq!(SyncConflictPolicy::FirstWriteWins.to_string(), "first-write-wins");
        assert_eq!(SyncConflictPolicy::Manual.to_string(), "manual");
    }
}
