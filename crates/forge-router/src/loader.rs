//! Forge Router - Loader

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LoaderState {
    Loading,
    Success,
    Error,
}

pub struct Loader<T> {
    pub state: LoaderState,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> Loader<T> {
    pub fn new() -> Self {
        Self {
            state: LoaderState::Loading,
            data: None,
            error: None,
        }
    }

    pub fn loading() -> Self {
        Self {
            state: LoaderState::Loading,
            data: None,
            error: None,
        }
    }

    pub fn success(data: T) -> Self {
        Self {
            state: LoaderState::Success,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(err: impl Into<String>) -> Self {
        Self {
            state: LoaderState::Error,
            data: None,
            error: Some(err.into()),
        }
    }

    pub fn is_loading(&self) -> bool {
        matches!(self.state, LoaderState::Loading)
    }

    pub fn is_success(&self) -> bool {
        matches!(self.state, LoaderState::Success)
    }

    pub fn is_error(&self) -> bool {
        matches!(self.state, LoaderState::Error)
    }
}

impl<T> Default for Loader<T> {
    fn default() -> Self {
        Self::new()
    }
}
