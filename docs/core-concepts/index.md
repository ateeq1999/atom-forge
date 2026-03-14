# Core Concepts

Atom Forge combines familiar web concepts with native desktop performance.

## Templates (.atom files)

Atom Forge uses `.atom` files powered by Atom Engine v5. These are component-based templates with a directive system:

```atom
@store(users)

@vstack(class: "gap-4") {
  @text("Welcome, {{ users.display_name() }}")
  @button("Logout") {
    @on(press: users.logout())
  }
}
```

## Stores (Pinia-style)

Stores are reactive state containers defined in Rust:

```rust
#[forge_store("users")]
pub struct UserStore {
    pub current_user: Option<User>,
}

impl UserStore {
    pub fn display_name(&self) -> String {
        self.current_user.as_ref()
            .map(|u| u.name.clone())
            .unwrap_or_else(|| "Guest".into())
    }
}
```

Use in templates:
```atom
@store(users)
{{ users.display_name() }}
```

## Queries (TanStack Query-style)

Async data fetching with automatic caching:

```rust
#[forge_query]
pub async fn get_user(id: String) -> Result<User, DbError> {
    db::users().find(id).fetch_one().await
}
```

```atom
@query(get_user, { id: $route.params.id }, as: user)
@if(user.is_loading) {
  @spinner
}
```

## File-Based Routing

Routes map from file paths:

| File | Route |
|------|-------|
| `screens/index.atom` | `/` |
| `screens/users/$id.atom` | `/users/:id` |
| `screens/__root.atom` | All routes |

## Lifecycle Hooks

```atom
@on_mount({
  analytics.track("page_view");
})

@on_unmount({
  cleanup();
})
```

## Design Tokens

Utility-first styling inspired by Tailwind CSS:

```atom
@vstack(class: "p-4 gap-2 bg-background") {
  @text("Hello", class: "text-lg font-bold text-foreground")
}
```

Tokens resolve to native rendering (taffy layout, wgpu draw calls).
