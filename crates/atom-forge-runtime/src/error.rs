//! Error Boundaries - Render error catching and fallback UI

use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct RenderError {
    pub message: String,
    pub stack: Option<String>,
    pub recoverable: bool,
}

impl RenderError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            stack: None,
            recoverable: true,
        }
    }

    pub fn with_stack(message: impl Into<String>, stack: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            stack: Some(stack.into()),
            recoverable: true,
        }
    }

    pub fn unrecoverable(mut self) -> Self {
        self.recoverable = false;
        self
    }
}

pub struct ErrorBoundary {
    pub id: String,
    pub error: Option<RenderError>,
    pub fallback: Option<Arc<dyn Fn(&RenderError) -> bool + Send + Sync>>,
}

impl ErrorBoundary {
    pub fn new() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            error: None,
            fallback: None,
        }
    }

    pub fn with_fallback(
        mut self,
        fallback: impl Fn(&RenderError) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.fallback = Some(Arc::new(fallback));
        self
    }

    pub fn catch(&mut self, error: RenderError) -> bool {
        self.error = Some(error.clone());

        if let Some(fallback) = &self.fallback {
            return fallback(&error);
        }

        true
    }

    pub fn reset(&mut self) {
        self.error = None;
    }

    pub fn is_error(&self) -> bool {
        self.error.is_some()
    }

    pub fn get_error(&self) -> Option<&RenderError> {
        self.error.as_ref()
    }
}

impl Default for ErrorBoundary {
    fn default() -> Self {
        Self::new()
    }
}

pub struct ErrorBoundaryRegistry {
    boundaries: Vec<ErrorBoundary>,
}

impl ErrorBoundaryRegistry {
    pub fn new() -> Self {
        Self {
            boundaries: Vec::new(),
        }
    }

    pub fn register(&mut self, boundary: ErrorBoundary) {
        self.boundaries.push(boundary);
    }

    pub fn catch_error(&mut self, error: RenderError) -> bool {
        for boundary in self.boundaries.iter_mut().rev() {
            if boundary.catch(error.clone()) {
                return true;
            }
        }
        false
    }

    pub fn reset_all(&mut self) {
        for boundary in &mut self.boundaries {
            boundary.reset();
        }
    }
}

impl Default for ErrorBoundaryRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_boundary_catch() {
        let mut boundary = ErrorBoundary::new();

        let result = boundary.catch(RenderError::new("Test error"));
        assert!(result);
        assert!(boundary.is_error());
    }

    #[test]
    fn test_error_boundary_reset() {
        let mut boundary = ErrorBoundary::new();

        boundary.catch(RenderError::new("Test error"));
        assert!(boundary.is_error());

        boundary.reset();
        assert!(!boundary.is_error());
    }

    #[test]
    fn test_error_boundary_with_fallback() {
        let mut boundary =
            ErrorBoundary::new().with_fallback(|e| e.message.contains("recoverable"));

        let result = boundary.catch(RenderError::new("recoverable error"));
        assert!(result);

        let result2 = boundary.catch(RenderError::new("fatal error"));
        assert!(result2);
    }
}
