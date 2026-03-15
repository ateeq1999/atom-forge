mod store;

use store::{AuthStore, UserRole};

fn main() {
    println!("Auth System - Atom Forge Example");
    println!("=================================");
    println!();
    
    let store = AuthStore::with_demo_user();
    
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        // Register a new user
        match store.register("john@example.com".to_string(), "John Doe".to_string(), UserRole::User).await {
            Ok(user) => println!("Registered: {} ({})", user.name, user.email),
            Err(e) => println!("Registration error: {}", e),
        }
        
        // Try to login
        println!("\nLogin attempts:");
        
        match store.login("john@example.com", "password").await {
            Ok(user) => println!("Logged in as: {} ({})", user.name, user.email),
            Err(e) => println!("Login error: {}", e),
        }
        
        match store.login("wrong@example.com", "password").await {
            Ok(user) => println!("Logged in as: {}", user.name),
            Err(e) => println!("Login error: {}", e),
        }
        
        match store.login("john@example.com", "password").await {
            Ok(user) => println!("Logged in as: {} ({})", user.name, user.email),
            Err(e) => println!("Login error: {}", e),
        }
        
        // Check auth state
        println!("\nAuth state:");
        println!("  Authenticated: {}", store.is_authenticated().await);
        
        if let Some(user) = store.get_current_user().await {
            println!("  Current user: {} ({})", user.name, user.email);
            println!("  Role: {:?}", user.role);
            println!("  Has Admin role: {}", store.has_role(UserRole::Admin).await);
            println!("  Has User role: {}", store.has_role(UserRole::User).await);
        }
        
        // Logout
        store.logout().await;
        println!("\nAfter logout:");
        println!("  Authenticated: {}", store.is_authenticated().await);
    });
    
    println!();
    println!("To run the full GUI app, use: forge dev");
}
