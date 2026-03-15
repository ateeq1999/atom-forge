use forge_runtime::prelude::*;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Domain types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct User {
    pub id: String,
    pub email: String,
    pub name: String,
    pub role: UserRole,
}

impl User {
    pub fn new(email: impl Into<String>, name: impl Into<String>, role: UserRole) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            email: email.into(),
            name: name.into(),
            role,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    Admin,
    #[default]
    User,
    Guest,
}

// ---------------------------------------------------------------------------
// Auth store
// ---------------------------------------------------------------------------

/// Reactive auth store.
///
/// Template usage:
/// ```atom
/// @store(AuthStore, as: auth)
/// @if(auth.is_authenticated)
///   Welcome, {{ auth.current_user.name }}!
/// @end
/// ```
#[forge_store("auth")]
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthStore {
    pub current_user: Option<User>,
    pub is_authenticated: bool,
    pub login_attempts: u32,
    pub is_locked: bool,
    pub error_message: Option<String>,
}

impl AuthStore {
    pub fn login_success(&mut self, user: User) {
        self.current_user = Some(user);
        self.is_authenticated = true;
        self.login_attempts = 0;
        self.error_message = None;
    }

    pub fn login_failure(&mut self, message: impl Into<String>) {
        self.login_attempts += 1;
        if self.login_attempts >= 3 {
            self.is_locked = true;
        }
        self.error_message = Some(message.into());
    }

    pub fn logout(&mut self) {
        self.current_user = None;
        self.is_authenticated = false;
        self.error_message = None;
    }

    pub fn has_role(&self, role: UserRole) -> bool {
        self.current_user.as_ref().map(|u| u.role == role).unwrap_or(false)
    }
}

// ---------------------------------------------------------------------------
// Login form
// ---------------------------------------------------------------------------

/// Form schema for the login screen.
///
/// ```atom
/// @form(LoginForm, as: login)
/// @bind(login.email)  → input[type=email]
/// @bind(login.password) → input[type=password]
/// ```
#[forge_form]
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoginForm {
    #[validate(email)]
    pub email: String,
    #[validate(min_length = 8)]
    pub password: String,
    pub remember_me: bool,
}

// ---------------------------------------------------------------------------
// Register form
// ---------------------------------------------------------------------------

#[forge_form]
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RegisterForm {
    #[validate(min_length = 2)]
    pub name: String,
    #[validate(email)]
    pub email: String,
    #[validate(min_length = 8)]
    pub password: String,
    #[validate(matches = "password")]
    pub confirm_password: String,
}

// ---------------------------------------------------------------------------
// Auth query — checks session validity
// ---------------------------------------------------------------------------

/// Validates the current session against the server.
#[forge_query]
pub async fn check_session() -> Result<Option<User>, forge_core::DbError> {
    // Stub — full implementation would call the auth API.
    Ok(None)
}

// ---------------------------------------------------------------------------
// Navigation guard — redirect unauthenticated users
// ---------------------------------------------------------------------------

/// Require an authenticated session before entering protected routes.
#[forge_guard]
pub async fn require_auth(ctx: &forge_core::RouteParams) -> forge_core::GuardResult {
    let _ = ctx;
    // Stub — real impl would check session token from AuthStore.
    forge_core::GuardResult::Allow
}
