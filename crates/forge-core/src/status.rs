//! Status enums used by queries, tasks, and the network layer.

use serde::{Deserialize, Serialize};

/// Lifecycle state of a `@query` or `@mutation`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum QueryStatus {
    /// No fetch has been initiated yet.
    #[default]
    Idle,
    /// A fetch is in-flight.
    Loading,
    /// The last fetch succeeded; data is fresh.
    Success,
    /// The last fetch succeeded but data may be outdated; a background
    /// refetch is in-flight (stale-while-revalidate).
    Stale,
    /// The last fetch failed; `error` is populated.
    Error,
}

/// Lifecycle state of a `@task` (long-running background operation).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    #[default]
    Idle,
    Running,
    Complete,
    Error,
    Cancelled,
    Paused,
}

/// Current network availability as detected by the OS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum NetworkStatus {
    #[default]
    Online,
    Offline,
    Unknown,
}
