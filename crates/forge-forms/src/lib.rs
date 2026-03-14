//! Forge Forms - Form validation system with React Hook Form / Zod inspiration

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormState<T> {
    pub fields: HashMap<String, FieldState<String>>,
    pub values: T,
    pub is_valid: bool,
    pub is_submitting: bool,
    pub errors: HashMap<String, String>,
    pub is_dirty: bool,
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

    pub fn reset(&mut self) {
        self.error = None;
        self.touched = false;
        self.dirty = false;
    }
}

impl<T: Default> Default for FieldState<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

pub trait Validator<T>: Send + Sync {
    fn validate(&self, value: &T, form: &dyn FormData) -> Result<(), ValidationError>;
}

pub trait FormData {
    fn get_field(&self, name: &str) -> Option<&dyn std::any::Any>;
}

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
pub struct Url;
pub struct Numeric;
pub struct Alpha;
pub struct Custom(pub String);

impl<T: AsRef<str>> Validator<T> for Required {
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
        if value.as_ref().trim().is_empty() {
            Err(ValidationError::new("This field is required"))
        } else {
            Ok(())
        }
    }
}

impl<T: AsRef<str>> Validator<T> for MinLength {
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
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
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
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
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
        let email = value.as_ref();
        let email_regex = Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap();

        if email_regex.is_match(email) {
            Ok(())
        } else {
            Err(ValidationError::new("Invalid email address"))
        }
    }
}

impl<T: AsRef<str>> Validator<T> for Url {
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
        let url = value.as_ref();
        if url.starts_with("http://") || url.starts_with("https://") {
            Ok(())
        } else {
            Err(ValidationError::new("Invalid URL"))
        }
    }
}

impl<T: AsRef<str>> Validator<T> for Numeric {
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
        let val = value.as_ref();
        if val.parse::<f64>().is_ok() {
            Ok(())
        } else {
            Err(ValidationError::new("Must be a number"))
        }
    }
}

impl<T: AsRef<str>> Validator<T> for Alpha {
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
        let val = value.as_ref();
        if val.chars().all(|c| c.is_alphabetic()) {
            Ok(())
        } else {
            Err(ValidationError::new("Must contain only letters"))
        }
    }
}

impl<T: AsRef<str>> Validator<T> for Matches {
    fn validate(&self, value: &T, form: &dyn FormData) -> Result<(), ValidationError> {
        if let Some(other) = form.get_field(&self.0) {
            if let Some(other_value) = other.downcast_ref::<String>() {
                if value.as_ref() == other_value {
                    return Ok(());
                }
            }
        }
        Err(ValidationError::new(format!("Must match {}", self.0)))
    }
}

impl<T: AsRef<str>> Validator<T> for OneOf {
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
        if self.0.iter().any(|v| v == value.as_ref()) {
            Ok(())
        } else {
            Err(ValidationError::new(format!(
                "Must be one of: {}",
                self.0.join(", ")
            )))
        }
    }
}

pub struct FormValidator {
    validators: HashMap<String, Vec<Box<dyn Validator<String> + Send + Sync>>>,
}

impl FormValidator {
    pub fn new() -> Self {
        Self {
            validators: HashMap::new(),
        }
    }

    pub fn add_validator(
        &mut self,
        field: &str,
        validator: Box<dyn Validator<String> + Send + Sync>,
    ) {
        self.validators
            .entry(field.to_string())
            .or_insert_with(Vec::new)
            .push(validator);
    }

    pub fn validate_field(&self, field: &str, value: &str, form: &dyn FormData) -> Option<String> {
        if let Some(field_validators) = self.validators.get(field) {
            for validator in field_validators {
                if let Err(error) = validator.validate(&value.to_string(), form) {
                    return Some(error.message);
                }
            }
        }
        None
    }

    pub fn validate_form(
        &self,
        values: &HashMap<String, String>,
        form: &dyn FormData,
    ) -> HashMap<String, String> {
        let mut errors = HashMap::new();

        for (field, field_validators) in &self.validators {
            if let Some(value) = values.get(field) {
                for validator in field_validators {
                    if let Err(error) = validator.validate(value, form) {
                        errors.insert(field.clone(), error.message);
                        break;
                    }
                }
            }
        }

        errors
    }
}

impl Default for FormValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub enum ValidationTrigger {
    OnBlur,
    OnChange,
    OnSubmit,
}

pub struct FormConfig {
    pub validate_on: ValidationTrigger,
    pub debounce_ms: u64,
}

impl Default for FormConfig {
    fn default() -> Self {
        Self {
            validate_on: ValidationTrigger::OnBlur,
            debounce_ms: 300,
        }
    }
}
