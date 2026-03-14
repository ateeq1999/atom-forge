//! Forge Forms - Form validation system

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormState<T> {
    pub fields: HashMap<String, FieldState>,
    pub values: T,
    pub is_valid: bool,
    pub is_submitting: bool,
    pub errors: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldState<T> {
    pub value: T,
    pub error: Option<String>,
    pub touched: bool,
    pub dirty: bool,
}

impl<T> FieldState<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            error: None,
            touched: false,
            dirty: false,
        }
    }

    pub fn set_value(&mut self, value: T) {
        self.dirty = true;
        self.value = value;
    }

    pub fn set_error(&mut self, error: Option<String>) {
        self.error = error;
    }

    pub fn mark_touched(&mut self) {
        self.touched = true;
    }
}

impl<T: Default> Default for FieldState<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

pub trait Validator<T> {
    fn validate(&self, value: &T) -> Result<(), ValidationError>;
}

#[derive(Debug, Clone)]
pub struct ValidationError {
    pub message: String,
    pub field: Option<String>,
}

impl ValidationError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            field: None,
        }
    }

    pub fn for_field(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            field: Some(field.into()),
        }
    }
}

pub struct Required;
pub struct MinLength(pub usize);
pub struct MaxLength(pub usize);
pub struct Email;
pub struct Min(pub f64);
pub struct Max(pub f64);
pub struct Matches(pub String);
pub struct OneOf(pub Vec<String>);

impl<T: AsRef<str>> Validator<T> for Required {
    fn validate(&self, value: &T) -> Result<(), ValidationError> {
        if value.as_ref().is_empty() {
            Err(ValidationError::new("This field is required"))
        } else {
            Ok(())
        }
    }
}

impl<T: AsRef<str>> Validator<T> for MinLength {
    fn validate(&self, value: &T) -> Result<(), ValidationError> {
        if value.as_ref().len() < self.0 {
            Err(ValidationError::new(format!(
                "Minimum length is {}",
                self.0
            )))
        } else {
            Ok(())
        }
    }
}

impl<T: AsRef<str>> Validator<T> for MaxLength {
    fn validate(&self, value: &T) -> Result<(), ValidationError> {
        if value.as_ref().len() > self.0 {
            Err(ValidationError::new(format!(
                "Maximum length is {}",
                self.0
            )))
        } else {
            Ok(())
        }
    }
}

impl<T: AsRef<str>> Validator<T> for Email {
    fn validate(&self, value: &T) -> Result<(), ValidationError> {
        let email = value.as_ref();
        if email.contains('@') && email.contains('.') {
            Ok(())
        } else {
            Err(ValidationError::new("Invalid email address"))
        }
    }
}
