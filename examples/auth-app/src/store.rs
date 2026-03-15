use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub name: String,
    pub role: UserRole,
    pub created_at: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum UserRole {
    Admin,
    User,
    Guest,
}

impl User {
    pub fn new(email: impl Into<String>, name: impl Into<String>, role: UserRole) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            email: email.into(),
            name: name.into(),
            role,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuthState {
    pub current_user: Option<User>,
    pub is_authenticated: bool,
    pub session_token: Option<String>,
    pub login_attempts: u32,
    pub locked: bool,
}

pub struct AuthStore {
    pub state: std::sync::Arc<tokio::sync::RwLock<AuthState>>,
    pub users: std::sync::Arc<tokio::sync::RwLock<HashMap<String, User>>>,
}

impl AuthStore {
    pub fn new() -> Self {
        Self {
            state: std::sync::Arc::new(tokio::sync::RwLock::new(AuthState::default())),
            users: std::sync::Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        }
    }

    pub fn with_demo_user() -> Self {
        let store = Self::new();
        
        // Add demo user synchronously using try_with
        let users = Arc::clone(&store.users);
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(async {
                let demo_user = User::new("demo@example.com", "Demo User", UserRole::User);
                let mut users = users.write().await;
                users.insert(demo_user.email.clone(), demo_user);
            });
        }).join().ok();
        
        store
    }

    pub async fn register(&self, email: String, name: String, role: UserRole) -> Result<User, String> {
        let mut users = self.users.write().await;
        
        if users.contains_key(&email) {
            return Err("User already exists".to_string());
        }
        
        let user = User::new(email.clone(), name, role);
        users.insert(email, user.clone());
        
        Ok(user)
    }

    pub async fn login(&self, email: &str, _password: &str) -> Result<User, String> {
        let mut state = self.state.write().await;
        
        if state.locked {
            return Err("Account is locked. Try again later.".to_string());
        }
        
        let users = self.users.read().await;
        
        if let Some(user) = users.get(email) {
            let token = uuid::Uuid::new_v4().to_string();
            state.current_user = Some(user.clone());
            state.is_authenticated = true;
            state.session_token = Some(token);
            state.login_attempts = 0;
            
            Ok(user.clone())
        } else {
            state.login_attempts += 1;
            if state.login_attempts >= 3 {
                state.locked = true;
            }
            Err("Invalid credentials".to_string())
        }
    }

    pub async fn logout(&self) {
        let mut state = self.state.write().await;
        state.current_user = None;
        state.is_authenticated = false;
        state.session_token = None;
    }

    pub async fn is_authenticated(&self) -> bool {
        let state = self.state.read().await;
        state.is_authenticated
    }

    pub async fn get_current_user(&self) -> Option<User> {
        let state = self.state.read().await;
        state.current_user.clone()
    }

    pub async fn has_role(&self, role: UserRole) -> bool {
        let state = self.state.read().await;
        state.current_user.as_ref().map(|u| u.role == role).unwrap_or(false)
    }
}

impl Default for AuthStore {
    fn default() -> Self {
        Self::new()
    }
}
