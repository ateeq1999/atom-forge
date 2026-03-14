# Testing Cookbook

## Unit Tests

### Testing stores

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_store_action() {
        let mut store = UserStore::default();
        store.set_name("Alice");
        assert_eq!(store.name(), "Alice");
    }
}
```

### Testing queries

```rust
#[forge_test]
async fn test_get_user(db: TestDatabase) {
    let user = db::users()
        .insert(NewUser { name: "Test".into() })
        .await
        .unwrap();
    
    assert!(!user.name.is_empty());
}
```

## Component Tests

### Rendering a component

```rust
#[test]
fn test_button_render() {
    let tree = render_component("button", json!({
        "label": "Click me",
        "variant": "default"
    }));
    
    assert_widget!(tree, text("Click me"));
}
```

### Snapshot testing

```rust
#[test]
fn test_card_snapshot() {
    let tree = render_component("card", json!({}));
    assert_snapshot!(tree);
}
```

### Widget assertions

```rust
#[test]
fn test_widget_tree() {
    let tree = render_component("list", json!({
        "items": ["a", "b", "c"]
    }));
    
    assert_widget!(tree, text("a"));
    assert_widget!(tree, class("flex"));
}
```

## Integration Tests

### Testing navigation

```rust
#[forge_e2e]
async fn test_navigation(app: TestApp) {
    app.navigate("/users");
    app.wait_for("#user-list").await;
    
    app.click("#user-1");
    assert!(app.url().contains("/users/1"));
}
```

### Testing forms

```rust
#[forge_e2e]
async fn test_form_submission(app: TestApp) {
    app.fill("#name", "Alice");
    app.click("#submit");
    
    app.wait_for(".success-message").await;
}
```

## Database Tests

### Using TestDatabase

```rust
#[forge_test]
async fn test_crud(db: TestDatabase) {
    // Create
    let id = db::users()
        .insert(NewUser { name: "Test" })
        .await
        .unwrap();
    
    // Read
    let user = db::users().find(id).fetch_one().await.unwrap();
    assert_eq!(user.name, "Test");
    
    // Update
    db::users().update(id).set("name", "Updated").await;
    
    // Delete
    db::users().delete(id).await;
}
```
