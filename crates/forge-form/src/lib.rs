//! Forge Forms - Form validation system with React Hook Form / Zod inspiration

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::future::Future;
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

pub struct FormHandle<T> {
    pub state: FormState<T>,
    validator: FormValidator,
    config: FormConfig,
}

impl<T: Default + 'static> FormHandle<T> {
    pub fn new() -> Self {
        Self {
            state: FormState {
                fields: HashMap::new(),
                values: T::default(),
                is_valid: false,
                is_submitting: false,
                errors: HashMap::new(),
                is_dirty: false,
            },
            validator: FormValidator::new(),
            config: FormConfig::default(),
        }
    }

    pub fn with_config(config: FormConfig) -> Self {
        Self {
            state: FormState {
                fields: HashMap::new(),
                values: T::default(),
                is_valid: false,
                is_submitting: false,
                errors: HashMap::new(),
                is_dirty: false,
            },
            validator: FormValidator::new(),
            config,
        }
    }

    pub fn register_field(&mut self, name: &str) {
        self.state
            .fields
            .insert(name.to_string(), FieldState::new(String::new()));
    }

    pub fn register_field_with_value(&mut self, name: &str, value: String) {
        self.state
            .fields
            .insert(name.to_string(), FieldState::new(value));
    }

    pub fn add_validator(
        &mut self,
        field: &str,
        validator: Box<dyn Validator<String> + Send + Sync>,
    ) {
        self.validator.add_validator(field, validator);
    }

    pub fn set_field_value(&mut self, name: &str, value: String) {
        if let Some(field) = self.state.fields.get_mut(name) {
            field.set_value(value);
        }
    }

    pub fn validate_field(&mut self, name: &str) -> Option<String> {
        if let Some(field) = self.state.fields.get(name) {
            let value = field.value.clone();
            let result = self.validator.validate_field(name, &value, &DummyFormData);
            if let Some(ref error) = result {
                if let Some(field) = self.state.fields.get_mut(name) {
                    field.set_error(Some(error.clone()));
                }
                self.state.errors.insert(name.to_string(), error.clone());
            } else {
                if let Some(field) = self.state.fields.get_mut(name) {
                    field.set_error(None);
                }
                self.state.errors.remove(name);
            }
            result
        } else {
            None
        }
    }

    pub fn validate_all(&mut self) -> bool {
        self.state.errors.clear();
        let mut all_valid = true;

        for (name, field) in &self.state.fields {
            if let Some(error) = self
                .validator
                .validate_field(name, &field.value, &DummyFormData)
            {
                self.state.errors.insert(name.clone(), error);
                all_valid = false;
            }
        }

        self.state.is_valid = all_valid && self.state.errors.is_empty();
        all_valid
    }

    pub fn submit<F>(&mut self, submit_fn: F) -> Result<(), FormSubmitError>
    where
        F: FnOnce(&T) -> Result<(), Box<dyn std::error::Error + Send + Sync>>,
    {
        if !self.validate_all() {
            return Err(FormSubmitError::ValidationFailed(self.state.errors.clone()));
        }

        self.state.is_submitting = true;

        let result = submit_fn(&self.state.values);

        self.state.is_submitting = false;

        result.map_err(FormSubmitError::SubmitFailed)
    }

    pub fn get_state(&self) -> &FormState<T> {
        &self.state
    }

    pub fn get_field_state(&self, name: &str) -> Option<&FieldState<String>> {
        self.state.fields.get(name)
    }

    pub fn is_valid(&self) -> bool {
        self.state.is_valid
    }

    pub fn is_submitting(&self) -> bool {
        self.state.is_submitting
    }

    pub fn get_errors(&self) -> &HashMap<String, String> {
        &self.state.errors
    }

    pub fn reset(&mut self) {
        self.state.errors.clear();
        self.state.is_valid = false;
        self.state.is_submitting = false;
        self.state.is_dirty = false;
        for field in self.state.fields.values_mut() {
            field.reset();
        }
    }
}

impl<T: Default + 'static> Default for FormHandle<T> {
    fn default() -> Self {
        Self::new()
    }
}

struct DummyFormData;

impl FormData for DummyFormData {
    fn get_field(&self, _name: &str) -> Option<&dyn std::any::Any> {
        None
    }
}

#[derive(Debug)]
pub enum FormSubmitError {
    ValidationFailed(HashMap<String, String>),
    SubmitFailed(Box<dyn std::error::Error + Send + Sync>),
}

impl std::fmt::Display for FormSubmitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FormSubmitError::ValidationFailed(errors) => {
                write!(f, "Validation failed: {:?}", errors)
            }
            FormSubmitError::SubmitFailed(e) => {
                write!(f, "Submit failed: {}", e)
            }
        }
    }
}

impl std::error::Error for FormSubmitError {}

// UniqueIn validator for async database checks
pub struct UniqueIn {
    pub table: String,
    pub column: String,
}

impl UniqueIn {
    pub fn new(table: &str, column: &str) -> Self {
        Self {
            table: table.to_string(),
            column: column.to_string(),
        }
    }
}

impl<T: AsRef<str>> Validator<T> for UniqueIn {
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
        // This is a stub - actual DB check would be async
        // In real implementation, this would query the database
        if value.as_ref().is_empty() {
            return Err(ValidationError::new(
                "Value cannot be empty for unique check",
            ));
        }
        Ok(())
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

impl<T: AsRef<str>> Validator<T> for Min {
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
        if let Ok(num) = value.as_ref().parse::<f64>() {
            if num >= self.0 {
                return Ok(());
            }
        }
        Err(ValidationError::new(format!("Must be at least {}", self.0)))
    }
}

impl<T: AsRef<str>> Validator<T> for Max {
    fn validate(&self, value: &T, _form: &dyn FormData) -> Result<(), ValidationError> {
        if let Ok(num) = value.as_ref().parse::<f64>() {
            if num <= self.0 {
                return Ok(());
            }
        }
        Err(ValidationError::new(format!("Must be at most {}", self.0)))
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

// ─────────────────────────────────────────────────────────────────────────────
// @form directive — injects FormContext into template scope as `name.*`
// ─────────────────────────────────────────────────────────────────────────────

/// Serialisable snapshot of a form — what `@form(FormStruct, as: name)` injects
/// into the template context under `name`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormContext {
    /// Per-field state serialised as `{ value, error, touched, dirty }`.
    pub fields: HashMap<String, FieldContext>,
    pub is_valid: bool,
    pub is_submitting: bool,
    /// All current validation errors as `{ field_name: error_message }`.
    pub errors: HashMap<String, String>,
    pub is_dirty: bool,
}

/// Per-field context exposed to templates.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldContext {
    pub value: String,
    pub error: Option<String>,
    pub touched: bool,
    pub dirty: bool,
}

impl From<&FieldState<String>> for FieldContext {
    fn from(s: &FieldState<String>) -> Self {
        Self {
            value: s.value.clone(),
            error: s.error.clone(),
            touched: s.touched,
            dirty: s.dirty,
        }
    }
}

impl<T> From<&FormState<T>> for FormContext {
    fn from(state: &FormState<T>) -> Self {
        Self {
            fields: state
                .fields
                .iter()
                .map(|(k, v)| (k.clone(), FieldContext::from(v)))
                .collect(),
            is_valid: state.is_valid,
            is_submitting: state.is_submitting,
            errors: state.errors.clone(),
            is_dirty: state.is_dirty,
        }
    }
}

/// Thread-safe form state that can be shared between the directive and event handlers.
pub type SharedForm<T> = Arc<RwLock<FormHandle<T>>>;

/// Directive handler for `@form(FormHandle, as: alias)`.
///
/// Serialise the current form state to JSON so Atom Engine can expose it to
/// templates as `alias.fields.field_name.value`, `alias.errors`, etc.
pub struct FormDirective<T> {
    handle: SharedForm<T>,
}

impl<T: Default + Send + Sync + 'static> FormDirective<T> {
    pub fn new(handle: SharedForm<T>) -> Self {
        Self { handle }
    }

    /// Snapshot the current form state as `serde_json::Value`.
    pub async fn snapshot(&self) -> serde_json::Value
    where
        T: Serialize,
    {
        let guard = self.handle.read().await;
        let ctx = FormContext::from(guard.get_state());
        serde_json::to_value(ctx).unwrap_or(serde_json::Value::Null)
    }

    /// Update a field value (called on input change events).
    pub async fn set_field(&self, field: &str, value: String) {
        self.handle.write().await.set_field_value(field, value);
    }

    /// Mark a field as touched (called on blur events).
    pub async fn touch_field(&self, field: &str) {
        if let Some(f) = self.handle.write().await.state.fields.get_mut(field) {
            f.mark_touched();
        }
    }

    /// Validate a single field and return its error (if any).
    pub async fn validate_field(&self, field: &str) -> Option<String> {
        self.handle.write().await.validate_field(field)
    }

    /// Validate all fields; returns `true` if the form is valid.
    pub async fn validate_all(&self) -> bool {
        self.handle.write().await.validate_all()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// @bind directive — reactive two-way binding between a field and an input widget
// ─────────────────────────────────────────────────────────────────────────────

/// Represents a `@bind(value: form.field_name.value)` binding.
///
/// `BindDirective` provides:
/// - `current_value()` — the current field value (for rendering)
/// - `on_change(new_value)` — called when the user edits the input
/// - `on_blur()` — called when the input loses focus (triggers per-field validation)
pub struct BindDirective<T: Default + Send + Sync + 'static> {
    form: SharedForm<T>,
    field_name: String,
}

impl<T: Default + Send + Sync + 'static> BindDirective<T> {
    pub fn new(form: SharedForm<T>, field_name: impl Into<String>) -> Self {
        Self {
            form,
            field_name: field_name.into(),
        }
    }

    /// Current field value for rendering.
    pub async fn current_value(&self) -> String {
        let guard = self.form.read().await;
        guard
            .get_field_state(&self.field_name)
            .map(|f| f.value.clone())
            .unwrap_or_default()
    }

    /// Called when the user changes the input value.
    pub async fn on_change(&self, value: String) {
        self.form
            .write()
            .await
            .set_field_value(&self.field_name, value);
    }

    /// Called when the input loses focus (triggers validation for this field).
    pub async fn on_blur(&self) {
        let mut guard = self.form.write().await;
        if let Some(f) = guard.state.fields.get_mut(&self.field_name) {
            f.mark_touched();
        }
        guard.validate_field(&self.field_name);
    }

    /// Current validation error (if any).
    pub async fn error(&self) -> Option<String> {
        self.form
            .read()
            .await
            .get_field_state(&self.field_name)
            .and_then(|f| f.error.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestFormData {
        values: HashMap<String, String>,
    }

    impl FormData for TestFormData {
        fn get_field(&self, name: &str) -> Option<&dyn std::any::Any> {
            self.values.get(name).map(|v| v as &dyn std::any::Any)
        }
    }

    #[test]
    fn test_field_state_new() {
        let state: FieldState<String> = FieldState::new("test".to_string());
        assert_eq!(state.value, "test");
        assert_eq!(state.error, None);
        assert!(!state.touched);
        assert!(!state.dirty);
    }

    #[test]
    fn test_field_state_set_value() {
        let mut state: FieldState<String> = FieldState::new("test".to_string());
        state.set_value("updated".to_string());
        assert_eq!(state.value, "updated");
        assert!(state.dirty);
    }

    #[test]
    fn test_field_state_set_error() {
        let mut state: FieldState<String> = FieldState::new("test".to_string());
        state.set_error(Some("Error message".to_string()));
        assert_eq!(state.error, Some("Error message".to_string()));
    }

    #[test]
    fn test_field_state_mark_touched() {
        let mut state: FieldState<String> = FieldState::new("test".to_string());
        state.mark_touched();
        assert!(state.touched);
    }

    #[test]
    fn test_field_state_reset() {
        let mut state: FieldState<String> = FieldState::new("test".to_string());
        state.set_value("updated".to_string());
        state.mark_touched();
        state.set_error(Some("error".to_string()));
        state.reset();
        assert_eq!(state.value, "updated");
        assert!(!state.touched);
        assert!(!state.dirty);
        assert_eq!(state.error, None);
    }

    #[test]
    fn test_required_validator_valid() {
        let validator = Required;
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator.validate(&"hello".to_string(), &form).is_ok());
    }

    #[test]
    fn test_required_validator_invalid() {
        let validator = Required;
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator.validate(&"".to_string(), &form).is_err());
        assert!(validator.validate(&"   ".to_string(), &form).is_err());
    }

    #[test]
    fn test_email_validator_valid() {
        let validator = Email;
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator
            .validate(&"test@example.com".to_string(), &form)
            .is_ok());
    }

    #[test]
    fn test_email_validator_invalid() {
        let validator = Email;
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator.validate(&"invalid".to_string(), &form).is_err());
        assert!(validator.validate(&"test@".to_string(), &form).is_err());
    }

    #[test]
    fn test_min_length_validator() {
        let validator = MinLength(5);
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator.validate(&"hello".to_string(), &form).is_ok());
        assert!(validator.validate(&"hi".to_string(), &form).is_err());
    }

    #[test]
    fn test_max_length_validator() {
        let validator = MaxLength(5);
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator.validate(&"hi".to_string(), &form).is_ok());
        assert!(validator
            .validate(&"hello world".to_string(), &form)
            .is_err());
    }

    #[test]
    fn test_min_validator() {
        let validator = Min(10.0);
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator.validate(&"15".to_string(), &form).is_ok());
        assert!(validator.validate(&"5".to_string(), &form).is_err());
    }

    #[test]
    fn test_max_validator() {
        let validator = Max(100.0);
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator.validate(&"50".to_string(), &form).is_ok());
        assert!(validator.validate(&"150".to_string(), &form).is_err());
    }

    #[test]
    fn test_url_validator() {
        let validator = Url;
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator
            .validate(&"https://example.com".to_string(), &form)
            .is_ok());
        assert!(validator
            .validate(&"http://example.com".to_string(), &form)
            .is_ok());
        assert!(validator
            .validate(&"example.com".to_string(), &form)
            .is_err());
    }

    #[test]
    fn test_numeric_validator() {
        let validator = Numeric;
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator.validate(&"123".to_string(), &form).is_ok());
        assert!(validator.validate(&"3.14".to_string(), &form).is_ok());
        assert!(validator.validate(&"abc".to_string(), &form).is_err());
    }

    #[test]
    fn test_alpha_validator() {
        let validator = Alpha;
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator.validate(&"hello".to_string(), &form).is_ok());
        assert!(validator.validate(&"hello123".to_string(), &form).is_err());
    }

    #[test]
    fn test_one_of_validator() {
        let validator = OneOf(vec![
            "red".to_string(),
            "blue".to_string(),
            "green".to_string(),
        ]);
        let form = TestFormData {
            values: HashMap::new(),
        };
        assert!(validator.validate(&"red".to_string(), &form).is_ok());
        assert!(validator.validate(&"blue".to_string(), &form).is_ok());
        assert!(validator.validate(&"yellow".to_string(), &form).is_err());
    }

    #[test]
    fn test_matches_validator() {
        let validator = Matches("password_confirm".to_string());
        let form = TestFormData {
            values: [("password_confirm".to_string(), "secret123".to_string())]
                .into_iter()
                .collect(),
        };
        assert!(validator.validate(&"secret123".to_string(), &form).is_ok());
        assert!(validator.validate(&"wrong".to_string(), &form).is_err());
    }

    #[test]
    fn test_form_validator_add_and_validate_field() {
        let mut validator = FormValidator::new();
        validator.add_validator("email", Box::new(Required));
        validator.add_validator("email", Box::new(Email));

        let form = TestFormData {
            values: HashMap::new(),
        };

        assert_eq!(
            validator.validate_field("email", "test@example.com", &form),
            None
        );
        assert_eq!(
            validator.validate_field("email", "invalid", &form),
            Some("Invalid email address".to_string())
        );
        assert_eq!(
            validator.validate_field("email", "", &form),
            Some("This field is required".to_string())
        );
    }

    #[test]
    fn test_form_validator_validate_form() {
        let mut validator = FormValidator::new();
        validator.add_validator("name", Box::new(Required));
        validator.add_validator("email", Box::new(Required));
        validator.add_validator("email", Box::new(Email));

        let values: HashMap<String, String> = [
            ("name".to_string(), "John".to_string()),
            ("email".to_string(), "invalid".to_string()),
        ]
        .into_iter()
        .collect();

        let form = TestFormData {
            values: values.clone(),
        };

        let errors = validator.validate_form(&values, &form);
        assert!(errors.contains_key("email"));
        assert!(!errors.contains_key("name"));
    }

    #[test]
    fn test_form_config_default() {
        let config = FormConfig::default();
        assert_eq!(config.validate_on, ValidationTrigger::OnBlur);
        assert_eq!(config.debounce_ms, 300);
    }

    #[test]
    fn test_validation_error_creation() {
        let error = ValidationError::new("Test error");
        assert_eq!(error.message, "Test error");
        assert_eq!(error.field, None);

        let error = ValidationError::for_field("email", "Invalid email");
        assert_eq!(error.message, "Invalid email");
        assert_eq!(error.field, Some("email".to_string()));
    }

    #[test]
    fn test_form_handle_creation() {
        #[derive(Default)]
        struct TestForm {
            name: String,
            email: String,
        }

        let mut form: FormHandle<TestForm> = FormHandle::new();
        form.register_field("name");
        form.register_field("email");

        let state = form.get_state();
        assert!(state.fields.contains_key("name"));
        assert!(state.fields.contains_key("email"));
        assert!(!state.is_valid);
    }

    #[test]
    fn test_form_handle_set_field_value() {
        #[derive(Default)]
        struct TestForm {
            name: String,
        }

        let mut form: FormHandle<TestForm> = FormHandle::new();
        form.register_field("name");

        form.set_field_value("name", "John".to_string());

        let field_state = form.get_field_state("name").unwrap();
        assert_eq!(field_state.value, "John");
        assert!(field_state.dirty);
    }

    #[test]
    fn test_form_handle_validate_field() {
        #[derive(Default)]
        struct TestForm {
            email: String,
        }

        let mut form: FormHandle<TestForm> = FormHandle::new();
        form.register_field("email");
        form.add_validator("email", Box::new(Required));
        form.add_validator("email", Box::new(Email));

        // Test invalid email
        form.set_field_value("email", "invalid".to_string());
        let error = form.validate_field("email");
        assert!(error.is_some());

        // Test valid email
        form.set_field_value("email", "test@example.com".to_string());
        let error = form.validate_field("email");
        assert!(error.is_none());
    }

    #[test]
    fn test_form_handle_validate_all() {
        #[derive(Default)]
        struct TestForm {
            name: String,
            email: String,
        }

        let mut form: FormHandle<TestForm> = FormHandle::new();
        form.register_field("name");
        form.register_field("email");
        form.add_validator("name", Box::new(Required));
        form.add_validator("email", Box::new(Required));
        form.add_validator("email", Box::new(Email));

        // Both empty - should fail
        let valid = form.validate_all();
        assert!(!valid);
        assert!(!form.is_valid());

        // Set valid values
        form.set_field_value("name", "John".to_string());
        form.set_field_value("email", "john@example.com".to_string());

        let valid = form.validate_all();
        assert!(valid);
        assert!(form.is_valid());
    }

    #[test]
    fn test_form_handle_submit_validation_fails() {
        #[derive(Default)]
        struct TestForm {
            name: String,
        }

        let mut form: FormHandle<TestForm> = FormHandle::new();
        form.register_field("name");
        form.add_validator("name", Box::new(Required));

        // Don't set value - validation should fail
        let result = form.submit(|_form| Ok(()));

        assert!(result.is_err());
        match result {
            Err(FormSubmitError::ValidationFailed(errors)) => {
                assert!(errors.contains_key("name"));
            }
            _ => panic!("Expected validation error"),
        }
    }

    #[test]
    fn test_form_handle_submit_success() {
        #[derive(Default)]
        struct TestForm {
            name: String,
        }

        let mut form: FormHandle<TestForm> = FormHandle::new();
        form.register_field("name");
        form.add_validator("name", Box::new(Required));

        // Set valid value
        form.set_field_value("name", "John".to_string());

        let result = form.submit(|_form| Ok(()));

        assert!(result.is_ok());
        assert!(!form.is_submitting());
    }

    #[test]
    fn test_form_handle_reset() {
        #[derive(Default)]
        struct TestForm {
            name: String,
        }

        let mut form: FormHandle<TestForm> = FormHandle::new();
        form.register_field("name");
        form.add_validator("name", Box::new(Required));

        form.set_field_value("name", "John".to_string());
        form.validate_all();

        assert!(form.is_valid());

        form.reset();

        let field_state = form.get_field_state("name").unwrap();
        assert!(!field_state.dirty);
        assert!(!field_state.touched);
        assert!(field_state.error.is_none());
    }

    #[test]
    fn test_unique_in_validator() {
        let validator = UniqueIn::new("users", "email");
        let form = TestFormData {
            values: HashMap::new(),
        };

        // Empty value should fail (stub behavior)
        assert!(validator.validate(&"".to_string(), &form).is_err());

        // Non-empty should pass (stub - real impl would check DB)
        assert!(validator
            .validate(&"test@example.com".to_string(), &form)
            .is_ok());
    }

    #[test]
    fn test_form_config_on_change_trigger() {
        let config = FormConfig {
            validate_on: ValidationTrigger::OnChange,
            debounce_ms: 500,
        };
        assert_eq!(config.validate_on, ValidationTrigger::OnChange);
        assert_eq!(config.debounce_ms, 500);
    }

    #[test]
    fn test_form_config_on_submit_trigger() {
        let config = FormConfig {
            validate_on: ValidationTrigger::OnSubmit,
            debounce_ms: 0,
        };
        assert_eq!(config.validate_on, ValidationTrigger::OnSubmit);
    }
}
