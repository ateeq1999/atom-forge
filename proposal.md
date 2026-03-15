# Atom Forge

### A Cross-Platform Desktop Application Framework in Pure Rust

**Version 1.0 · March 2026**

> Built on Atom Engine v5 · Pinia-inspired stores · TanStack Query data layer  
> Drizzle-style ORM · File-based routing · Vue lifecycle hooks · `wgpu` GPU rendering

---

## 1. What Atom Forge Is

Atom Forge is a full-stack desktop application framework for Rust. You build the entire application — UI, state, data queries, database, and routing — in `.atom` templates using the `@directive{}` syntax powered by Atom Engine v5. Rust handles the implementation layer: stores, queries, migrations, and lifecycle hooks. The framework wires everything together.

The design borrows the best ideas from the web ecosystem and adapts them for native desktop:

| Inspiration | Concept borrowed | Atom Forge equivalent |
|---|---|---|
| Atom Engine v5 | Template engine — Tera-based `@directive{}` system | `@`-directives, `@props`, `@use`/`@slot`/`@fill`, `@push`/`@stack` |
| TanStack Start | File-based routing + loaders | `screens/` directory + `@loader` |
| TanStack Query | Async query lifecycle | `@query` / `@mutation` directives |
| Pinia | Typed reactive stores | `@store` + `#[forge_store]` |
| Tailwind CSS | Utility token styling | `class=` prop system with design tokens |
| shadcn/ui | Composable owned components | Forge UI component library |
| Vue.js | Lifecycle hooks | `@on_mount`, `@on_update`, `@on_unmount` |
| Drizzle ORM | Type-safe schema + query builder | `forge-db` crate |
| Framer Motion | Declarative animations | `@animate` / `@transition` / `@stagger` |
| React Hook Form | Form validation schema | `#[forge_form]` + `@form` |
| Vue plugins | Extension system | `#[forge_plugin]` + `.plugin()` |

Zero JavaScript. Zero WebView. Zero Electron. Pure Rust — cold start under 5 ms, binary under 20 MB.

---

## 2. The Atom Engine Foundation

Atom Forge is built directly on **Atom Engine v5** ([github.com/ateeq1999/atom-engine](https://github.com/ateeq1999/atom-engine)). Understanding this layer is essential because every `.atom` template in Atom Forge is processed by Atom Engine before anything else happens.

### 2.1 What Atom Engine Is

Atom Engine is a template layer built on top of [Tera](https://keats.github.io/tera/), the mature, battle-tested Rust template engine. It takes everything Tera provides — a fast Jinja2-compatible parser, a proven expression evaluator, template inheritance, filters, functions, and auto-escaping — and adds the things Tera deliberately leaves out: typed component props, named slots, a composable component model, and a clean `@directive{}` surface syntax that compiles down to Tera at parse time.

The design philosophy is **don't replace what works**. Tera's rendering pipeline, its filter and function registry, its `Context` type, its inheritance and include systems — all remain intact and reachable. Atom Engine is a pre-processing and component layer that sits in front of Tera, not a fork of it.

### 2.2 The Processing Pipeline

```
.atom source file
       │
       ▼  Atom Engine pre-processor
   @directive parser  →  desugars to Tera-native {% %} / {{ }}
   component resolver →  flattens @use / @slot / @fill into Tera blocks
   props validator    →  checks types + required fields before render
       │
       ▼  standard Tera instance
   Tera::render()     →  evaluated against a Tera Context
       │
       ▼
   String / WidgetTree output
```

Every `.atom` template is ultimately a Tera template. All of Tera's built-in filters, functions, testers, and expression operators are available in every `.atom` template, unchanged.

### 2.3 Installation (`Cargo.toml`)

```toml
[dependencies]
atom-engine = "5"

# Optional features
atom-engine = { version = "5", features = ["parallel", "async", "pool-alloc"] }
```

| Feature flag | Description |
|---|---|
| `parallel` | Enable parallel rendering with Rayon |
| `async` | Enable async template rendering with Tokio |
| `pool-alloc` | Enable memory pooling for allocations |

### 2.4 Built-in Filters Available in Every `.atom` Template

Because Atom Engine wraps Tera, the full filter set is always available:

| Category | Filters |
|---|---|
| String | `upper`, `lower`, `capitalize`, `title`, `camel_case`, `pascal_case`, `snake_case`, `kebab_case`, `truncate`, `slugify`, `pluralize`, `replace`, `remove`, `prepend`, `append`, `strip`, `nl2br`, `word_count`, `char_count`, `starts_with`, `ends_with`, `contains` |
| Collection | `first`, `last`, `length`, `reverse`, `sort`, `group_by`, `where`, `pluck`, `join`, `slice`, `uniq`, `shuffle`, `map`, `filter`, `each`, `reduce`, `flatten`, `partition` |
| Number | `round`, `abs`, `format`, `min`, `max`, `sum`, `avg`, `ceil`, `floor` |
| Date | `date(format?)` |
| HTML | `escape_html`, `safe`, `strip_tags` |
| Encoding | `json_decode`, `urlescape`, `urlunescape`, `base64_encode`, `base64_decode` |
| Conditional | `default`, `when`, `coalesce`, `defined`, `undefined`, `empty`, `not_empty` |

### 2.5 Global Functions Available in Templates

| Function | Description |
|---|---|
| `dump(...)` / `log(...)` | Debug output to stderr |
| `range(start?, end, step_by?)` | Generate range array |
| `now(utc?, timestamp?)` | Current datetime |
| `uuid()` | Generate UUID v4 |
| `random(min, max)` | Random number in range |
| `choice(array)` | Random array element |
| `md5(string)` / `sha256(string)` | Hash functions |
| `repeat(content, count, separator?)` | Repeat string |
| `times(times, start?, step?)` / `loop(from, to, ...)` | Sequence generators |
| `iterate(array, limit?, skip?)` | Iterate with metadata |
| `object(keys, values)` | Create object from arrays |
| `merge(array1, array2)` | Merge arrays |
| `chunk(array, size)` | Chunk array into pages |
| `zip(arrays)` / `compact(array)` | Zip and remove nulls |
| `env(key)` | Get environment variable |
| `file_exists(path)` | Check if file exists |

---

## 3. The `@`-Directive System

Atom Engine introduces one new sigil — `@` — that owns the component model. Everything starting with `@` is an Atom directive; everything else passes through to Tera verbatim.

```
Block directive:     @name(args) { body }
Self-closing:        @!name(args)
Inline value:        {{ @name(args) }}
Continuation:        } @elseif(args) {   } @else {   } @empty {
```

The `@` sigil was chosen specifically because Tera's own syntax (`{% %}`, `{{ }}`, `{# #}`) uses `{` and `%` as its primary characters. The `@` character is unused in Tera syntax, meaning the Atom pre-processor can identify every `@`-prefixed construct unambiguously on a first pass without touching anything Tera already owns.

### 3.1 Control Flow Directives

| Directive | Compiles to | Notes |
|---|---|---|
| `@if(cond) { } @elseif(cond) { } @else { }` | `{% if %}` / `{% elif %}` / `{% else %}` | Full Tera expression support |
| `@unless(cond)` | `{% if not cond %}` | Negated shorthand |
| `@each(x in items) { } @empty { }` | `{% for x in items %}` / `{% else %}` | Injects `$index`, `$number`, `$first`, `$last`, `$total`, `$even`, `$odd`, `$key` |
| `@for(i in range(n))` | `{% for i in range(end=n) %}` | Numeric range loop |
| `@while(cond)` | guarded for loop | Max-iteration safety guard |
| `@switch(val) { @case("x") { } @default { } }` | if/elif/else chain | Value-dispatch pattern |
| `@let(x = expr)` / `@set` | `{% set %}` | `@const` prevents re-assignment |

### 3.2 Component Directives

| Directive | Purpose |
|---|---|
| `@props({ name: Type = default })` | Declare typed component contract; validates context before render |
| `@use('path/component', { props }) { }` | Render a component with block slot content |
| `@!use('path/component', { props })` | Self-closing component (no slot content) |
| `@slot` / `@fill(name)` | Define named slot outlets and provide fill content |
| `@provide(key, value)` / `@inject(key)` | React-style context propagation across component tree |
| `@push(name) { }` / `@prepend(name) { }` | Push content into named stacks |
| `{{ "scripts" \| stack }}` | Render accumulated stack content |
| `@once { }` | Render content only once even if included multiple times |

### 3.3 Layout Directives

| Directive | Compiles to |
|---|---|
| `@extends('layout')` | `{% extends "layout" %}` |
| `@section(name) { }` | `{% block name %} … {% endblock %}` |
| `@yield(name)` | `{% block name %}{% endblock %}` |
| `@include('partial')` | `{% include "partial" %}` |
| `@includeWhen(cond, 'partial')` | `{% if cond %}{% include %}{% endif %}` |
| `@includeUnless(cond, 'partial')` | `{% if not cond %}{% include %}{% endif %}` |
| `@includeFirst(['a', 'b'])` | `{% include ["a", "b"] ignore missing %}` |
| `@includeEach(items, 'partial')` | loop + include |

---

## 4. Architecture

```
┌────────────────────────────────────────────────────────────────┐
│  .atom templates  ·  screens/  ·  components/                  │
│  @directive{} UI · @query · @store · @on_mount · Forge UI      │
└──────────────────────────┬─────────────────────────────────────┘
                           │  Atom Engine v5
                           │  @directive parser → Tera
                           │  component resolver, props validator
                           ▼
┌────────────────────────────────────────────────────────────────┐
│  Forge Runtime                                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │
│  │  Store Layer │  │  Query Layer │  │  Lifecycle Manager   │  │
│  │  (Pinia-like)│  │  (TQ-like)   │  │  mount/update/unmount│  │
│  └──────────────┘  └──────────────┘  └──────────────────────┘  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │
│  │  Router      │  │  forge-db    │  │  Signal Graph        │  │
│  │  (file-based)│  │  (Drizzle-   │  │  (dirty-flag diffing)│  │
│  └──────────────┘  └──────────────┘  └──────────────────────┘  │
└──────────────────────────┬─────────────────────────────────────┘
                           │
               ┌───────────┴───────────┐
               │   Layout  (taffy)     │
               │   Rendering (wgpu)    │
               │   Text (cosmic-text)  │
               │   Windowing (winit)   │
               └───────────────────────┘
                  Windows · macOS · Linux
```

**Crate stack:** `atom-engine` · `forge-runtime` · `forge-core` · `forge-macros` · `forge-db` · `forge-ui` · `forge-lsp` · `taffy` · `wgpu` · `winit` · `cosmic-text` · `tokio` · `sqlx` · `notify`

---

## 5. Project Structure

```
my-app/
  src/
    main.rs              ← AtomForge::new().run()
    stores/              ← #[forge_store] Pinia-style stores
    queries/             ← #[forge_query] and #[forge_mutation]
    forms/               ← #[forge_form] form schemas + validators
    animations/          ← #[forge_animation] keyframe definitions
    tasks/               ← #[forge_task] long-running background work
    db/
      schema.rs          ← forge-db table! macro definitions
      seeds/
      migrations/        ← auto-generated migration files
    i18n/                ← translation TOML files
  screens/               ← file-based routes (.atom files)
    __root.atom          ← root layout (wraps all screens)
    index.atom
    settings/
      index.atom
      account.atom
    users/
      index.atom
      $id.atom           ← dynamic segment
  components/            ← reusable .atom components
    forge-ui/            ← installed Forge UI components (owned)
  assets/
    fonts/
    icons/
    images/
  tests/
    stores/              ← #[forge_test] store unit tests
    queries/             ← query unit tests with TestDatabase
    components/          ← component render tests
    e2e/                 ← #[forge_e2e] integration tests
    snapshots/           ← insta-style snapshot files
  forge.toml             ← project config (theme, db, window defaults)
  Cargo.toml
```

`main.rs` entry point:

```rust
#[tokio::main]
async fn main() {
    AtomForge::new()
        .screens("screens/")
        .components("components/")
        .database("sqlite://app.db")
        .plugin(AnalyticsPlugin::default())
        .run()
        .await;
}
```

---

## 6. File-Based Router

Screens map to navigation paths by filename — identical to TanStack Start:

| File | Path |
|---|---|
| `screens/__root.atom` | Root layout — wraps every screen |
| `screens/index.atom` | `/` |
| `screens/settings/index.atom` | `/settings` |
| `screens/settings/account.atom` | `/settings/account` |
| `screens/users/$id.atom` | `/users/:id` |
| `screens/users/$id/edit.atom` | `/users/:id/edit` |

Navigation from templates:

```atom
@navigate("/users/{{ user.id }}")
@navigate.back()
@navigate.replace("/login")
```

`__root.atom` wraps every screen and holds the persistent shell:

```atom
{{-- screens/__root.atom --}}
@hstack {
  @!use('components/sidebar')
  @vstack(class: "flex-1") {
    @!use('components/titlebar')
    @outlet   {{-- active screen renders here --}}
  }
}
```

### 6.1 Route Loaders

```rust
#[forge_loader]
pub async fn load_user_screen(params: RouteParams) -> Result<UserScreenData, LoaderError> {
    let user = db::users().find(&params.id).fetch_one().await?;
    Ok(UserScreenData { user })
}
```

```atom
{{-- screens/users/$id.atom --}}
@loader(load_user_screen, as: loader)

@if(loader.is_loading) {
  @!use('forge-ui/skeleton', { class: "w-full h-64" })
} @else {
  @text(loader.data.user.name)
}
```

### 6.2 Search Params

```atom
@searchParams(as: params)

@!use('forge-ui/input', {
  label: "Search",
  @bind(value: params.q),
  @on(change: params.set("q", $event))
})
```

### 6.3 Parallel Routes (Named Outlets)

```atom
{{-- screens/dashboard/__layout.atom --}}
@hstack {
  @outlet                     {{-- main content --}}
  @outlet(name: "sidebar")    {{-- secondary panel --}}
}
```

```
screens/dashboard/
  analytics.atom              ← renders in main @outlet
  @sidebar/analytics.atom     ← renders in @outlet(name: "sidebar")
```

---

## 7. Store Layer — Pinia-Inspired

Stores are reactive, typed state containers defined in Rust and used directly in templates. The design mirrors Pinia's `defineStore` — state, getters, and actions — but in Rust.

### 7.1 Defining a Store

```rust
// src/stores/user_store.rs
#[forge_store("users")]
pub struct UserStore {
    // State
    pub current_user: Option<User>,
    pub theme: Theme,
    pub sidebar_open: bool,
}

impl UserStore {
    // Getter — computed from state, memoised
    pub fn display_name(&self) -> String {
        self.current_user
            .as_ref()
            .map(|u| u.name.clone())
            .unwrap_or("Guest".into())
    }

    // Action — mutates state, can be async
    pub async fn login(&mut self, email: String, password: String) -> Result<(), AuthError> {
        let user = auth::verify(&email, &password).await?;
        self.current_user = Some(user);
        Ok(())
    }

    pub fn logout(&mut self) {
        self.current_user = None;
    }

    pub fn toggle_sidebar(&mut self) {
        self.sidebar_open = !self.sidebar_open;
    }
}
```

### 7.2 Using a Store in Templates

```atom
@store(users)

@hstack(class: "items-center gap-4") {
  @text("Welcome, {{ users.display_name() }}")

  @if(users.sidebar_open) {
    @!use('components/sidebar')
  }

  @button("Toggle Sidebar") {
    @on(press: users.toggle_sidebar())
  }

  @button("Logout") {
    @on(press: users.logout())
  }
}
```

`@store(name)` injects the named store into scope. Its state fields, getters, and actions are accessed directly by name. When any reactive state field changes, only the subtree that reads it re-renders.

### 7.3 Persisted Stores

```rust
#[forge_store("settings", persist = true)]   // auto-saved to app data dir
pub struct SettingsStore {
    pub theme: Theme,
    pub font_size: u8,
    pub language: String,
}
```

`persist = true` serialises the store to disk (JSON in the platform app-data directory) and rehydrates on startup — no manual `serde` wiring required.

### 7.4 Cross-Store Access

```rust
#[forge_store("cart")]
pub struct CartStore {
    items: Vec<CartItem>,
    #[inject_store]
    user: Arc<UserStore>,
}

impl CartStore {
    pub fn total(&self) -> f64 {
        if self.user.current_user.is_some() {
            self.items.iter().map(|i| i.price).sum()
        } else { 0.0 }
    }
}
```

---

## 8. Query Layer — TanStack Query Inspired

`@query` and `@mutation` directives mirror TanStack Query's `useQuery` and `useMutation` hooks — managing loading, error, stale, and success states automatically.

### 8.1 Defining Queries and Mutations

```rust
// src/queries/users.rs
#[forge_query]
pub async fn get_user(id: String) -> Result<User, DbError> {
    db::users().find(id).fetch_one().await
}

#[forge_query]
pub async fn list_users(page: u32, search: Option<String>) -> Result<PaginatedResult<User>, DbError> {
    db::users()
        .when(search.is_some(), |q| q.where(|u| u.name.ilike(search.unwrap())))
        .order_by(UserCol::CreatedAt)
        .paginate(page, 20)
        .fetch()
        .await
}

#[forge_mutation]
pub async fn update_user(user: User) -> Result<User, DbError> {
    db::users().update(&user).fetch_one().await
}

#[forge_mutation]
pub async fn delete_user(id: String) -> Result<(), DbError> {
    db::users().delete(id).execute().await
}
```

### 8.2 Using Queries in Templates

```atom
@query(get_user, { id: $route.params.id }, as: user_query)
@mutation(update_user, invalidates: ["get_user", "list_users"], as: update)

@switch(user_query.status) {
  @case("loading") {
    @!use('forge-ui/skeleton', { class: "w-full h-48 rounded-xl" })
  }
  @case("error") {
    @!use('forge-ui/alert', { variant: "destructive" }) {
      @fill(title) { Could not load user }
      @fill(body)  { {{ user_query.error.message }} }
      @fill(action) {
        @button("Retry") { @on(press: user_query.refetch()) }
      }
    }
  }
  @case("success") {
    @let(user = user_query.data)
    @text(user.name, class: "text-2xl font-bold")
  }
}
```

### 8.3 Real-Time Subscriptions

```rust
#[forge_subscription]
pub async fn watch_messages(channel_id: String) -> impl Stream<Item = Vec<Message>> {
    db::messages()
        .filter(|m| m.channel_id.eq(&channel_id))
        .order_by(MessageCol::CreatedAt)
        .subscribe()
}
```

```atom
@subscribe(watch_messages, { channel_id: active_channel_id }, as: messages)

@each(msg in messages.data) {
  @!use('components/message-bubble', { msg })
} @empty {
  @text("No messages yet.", class: "text-muted-foreground")
}
```

`@subscribe` is like `@query` but backed by a `Stream` — the widget subtree re-renders on every new emission.

---

## 9. Database Layer — `forge-db`

`forge-db` is a Drizzle-ORM-inspired, type-safe schema definition and query builder for Rust.

### 9.1 Schema Definition

```rust
// src/db/schema.rs
table!(users {
    id:         Uuid,        primary_key, default: Uuid::new_v4(),
    name:       Text,        not_null,
    email:      Text,        not_null, unique,
    role:       Text,        not_null, default: "user",
    created_at: Timestamp,   not_null, default: now(),
});

table!(posts {
    id:         Uuid,        primary_key, default: Uuid::new_v4(),
    title:      Text,        not_null, #[searchable],
    body:       Text,        not_null, #[searchable],
    author_id:  Uuid,        not_null, references: users.id,
    published:  Boolean,     not_null, default: false,
    created_at: Timestamp,   not_null, default: now(),
});
```

### 9.2 Type-Safe Query Builder

```rust
// Select with joins
let users_with_posts = db::users()
    .join(db::posts(), |u, p| u.id.eq(p.author_id))
    .select(|u, p| (u.name, p.title))
    .fetch_all()
    .await?;

// Insert
db::users()
    .insert(NewUser { name: "Alice".into(), email: "alice@example.com".into() })
    .execute()
    .await?;

// Update with conditions
db::users()
    .where(|u| u.id.eq(&user_id))
    .update(|u| u.role.set("admin"))
    .execute()
    .await?;
```

### 9.3 Full-Text Search

```rust
#[forge_query]
pub async fn search_posts(query: String) -> Result<Vec<Post>, DbError> {
    db::posts()
        .search(query)          // FTS5 on SQLite, pg_trgm on PostgreSQL
        .highlight("title")     // wraps matched terms in <mark>
        .rank_by_relevance()
        .fetch_all()
        .await
}
```

### 9.4 Multi-Database Support

```toml
# forge.toml
[database.default]
url = "sqlite://app.db"

[database.analytics]
url = "sqlite://analytics.db"
```

```rust
#[forge_query(database = "analytics")]
pub async fn get_event_count() -> Result<i64, DbError> {
    db::events().count().fetch_one().await
}
```

### 9.5 Seed Files

```rust
// src/db/seeds/users.rs
#[forge_seed]
pub async fn seed_users(db: &Database) -> Result<(), DbError> {
    db::users().insert_many(vec![
        NewUser { name: "Alice".into(), email: "alice@example.com".into(), role: Role::Admin },
        NewUser { name: "Bob".into(),   email: "bob@example.com".into(),   role: Role::User },
    ])
    .on_conflict_ignore()
    .execute(db)
    .await
}
```

---

## 10. Lifecycle Hooks

```atom
{{-- screens/users/$id.atom --}}
@store(users)

@on_mount({
  users.set_active_id($route.params.id);
  analytics.track("user_viewed", { id: $route.params.id });
})

@on_update($route.params.id, {
  users.set_active_id($route.params.id);
})

@on_unmount({
  users.clear_active_id();
})
```

| Hook | Fires when |
|---|---|
| `@on_mount` | Screen enters the widget tree |
| `@on_update(dep)` | Watched dependency changes value |
| `@on_unmount` | Screen leaves the widget tree |

---

## 11. Animation System — `@animate` and `@transition`

Built on top of the wgpu render loop. The animation runtime maintains a `Vec<ActiveAnimation>` ticked every frame — pure linear interpolation on f32 properties (position, scale, opacity, colour, rotation). Inspired by Framer Motion.

### 11.1 `@transition` — Enter/Exit Animations

```atom
@each(item in items) {
  @transition(
    enter:    "fade-in slide-up",
    exit:     "fade-out slide-down",
    duration: 200,
    easing:   "ease-out"
  ) {
    @!use('components/item-card', { item })
  }
}
```

When items enter the widget tree it plays the `enter` animation; when they are removed it plays `exit` before removing the node (deferred removal).

### 11.2 `@animate` — Reactive Property Animation

```atom
@button("Click me") {
  @animate(
    scale:    pressed ? 0.95 : 1.0,
    opacity:  disabled ? 0.5 : 1.0,
    duration: 150
  )
  @on(press: handle_press())
}
```

`@animate` watches its property expressions. When any expression changes value it interpolates from the old value to the new over `duration` ms.

Easing functions: `linear`, `ease-in`, `ease-out`, `ease-in-out`, `spring(mass, stiffness, damping)`.

### 11.3 Keyframe Animations

```rust
// src/animations/spin.rs
#[forge_animation("spin")]
pub fn spin() -> Keyframes {
    Keyframes::new()
        .at(0.0,  |f| f.rotate(0.0))
        .at(1.0,  |f| f.rotate(360.0))
        .duration(1000)
        .easing(Easing::Linear)
        .repeat(Repeat::Infinite)
}
```

```atom
@!use('forge-ui/spinner') {
  @keyframe("spin")
}
```

### 11.4 `@stagger` — Cascading List Animations

```atom
@stagger(delay: 50) {
  @each(item in items) {
    @!use('components/card', { item })
  }
}
```

`@stagger` applies a cumulative delay of `delay * index` ms to each child's entrance animation, producing cascading list reveals.

---

## 12. Form Validation — `#[forge_form]`

Inspired by React Hook Form and Zod. `#[forge_form]` generates per-field `value`, `error`, `touched`, `dirty` state, and form-level `is_valid`, `is_submitting`, `errors`.

### 12.1 Form Schema

```rust
// src/forms/create_user.rs
#[forge_form]
pub struct CreateUserForm {
    #[validate(min_length = 2, max_length = 100)]
    pub name: String,

    #[validate(email, custom = "unique_email")]
    pub email: String,

    #[validate(min_length = 8, matches = "confirm_password")]
    pub password: String,

    #[validate(required)]
    pub confirm_password: String,

    #[validate(one_of = ["admin", "user", "guest"])]
    pub role: String,
}
```

### 12.2 Custom Validators

```rust
#[forge_validator]
pub async fn unique_email(value: &str) -> Result<(), ValidationError> {
    let exists = db::users().filter(|u| u.email.eq(value)).exists().await?;
    if exists {
        Err(ValidationError::new("Email is already registered"))
    } else {
        Ok(())
    }
}
```

### 12.3 Using Forms in Templates

```atom
@form(CreateUserForm, as: form) {

  @!use('forge-ui/input', {
    label:       "Full Name",
    placeholder: "Jane Doe",
    @bind(value: form.name.value),
    error:       form.name.error,
    touched:     form.name.touched
  })

  @!use('forge-ui/input', {
    label:  "Email",
    type:   "email",
    @bind(value: form.email.value),
    error:  form.email.error,
  })

  @!use('forge-ui/input', {
    label: "Password",
    type:  "password",
    @bind(value: form.password.value),
    error: form.password.error,
  })

  @!use('forge-ui/button', { disabled: !form.is_valid || form.is_submitting }) {
    @on(press: form.submit(create_user_fn))
    @if(form.is_submitting) { Creating… } @else { Create Account }
  }
}
```

Validation runs on blur (per field) and on submit (all fields). Async validators debounce at 300 ms.

---

## 13. Plugin System — `#[forge_plugin]`

Plugins allow third-party crates to register stores, directives, lifecycle interceptors, and template helpers — modelled on Vue's `app.use(plugin)`.

### 13.1 Defining a Plugin

```rust
pub struct AnalyticsPlugin {
    pub api_key: String,
    pub endpoint: String,
}

impl ForgePlugin for AnalyticsPlugin {
    fn name(&self) -> &str { "analytics" }

    fn install(&self, app: &mut ForgeApp) {
        app.register_store::<AnalyticsStore>();
        app.register_directive(TrackDirective::new(self.api_key.clone()));
        app.on_screen_mount(|screen| analytics::track_screen(screen.path()));
        app.register_helper("analytics_id", |_args| {
            Value::Str(uuid::Uuid::new_v4().to_string())
        });
    }
}
```

### 13.2 Installing Plugins

```rust
AtomForge::new()
    .plugin(AnalyticsPlugin { api_key: env!("ANALYTICS_KEY"), endpoint: "..." })
    .plugin(SentryPlugin::new(env!("SENTRY_DSN")))
    .plugin(I18nPlugin::new("en", "src/i18n/"))
    .run()
    .await;
```

---

## 14. Style System — Tailwind-Inspired Design Tokens

Every widget and Forge UI component accepts a `class` prop with utility tokens. The token system mirrors Tailwind's mental model but resolves to GPU draw calls at render time — no CSS, no browser, no stylesheet parsing.

```atom
@vstack(class: "p-6 gap-4 bg-background") {
  @hstack(class: "items-center justify-between") {
    @text("Users", class: "text-2xl font-bold text-foreground")
    @!use('forge-ui/button', { class: "ml-auto" }) { Add User }
  }

  @use('forge-ui/card', { class: "rounded-lg border shadow-sm" }) {
    @fill(body) {
      @each(user in users) {
        @hstack(class: "px-4 py-3 hover:bg-muted/50 items-center gap-3") {
          @!use('forge-ui/avatar', { src: user.avatar_url, fallback: user.name })
          @vstack(class: "gap-0.5") {
            @text(user.name, class: "text-sm font-medium")
            @text(user.email, class: "text-xs text-muted-foreground")
          }
          @spacer
          @!use('forge-ui/badge', { label: user.role, variant: user.role })
        }
      }
    }
  }
}
```

| Category | Examples | Resolves to |
|---|---|---|
| Spacing | `p-4`, `px-6`, `gap-2`, `m-auto` | Pixels via taffy layout |
| Typography | `text-sm`, `font-bold`, `text-muted-foreground` | cosmic-text config |
| Color | `bg-background`, `text-foreground`, `border-border` | Theme colour values |
| Size | `w-full`, `h-12`, `max-w-lg`, `min-h-screen` | taffy size constraints |
| Flex/Grid | `flex-1`, `items-center`, `justify-between`, `grid-cols-3` | taffy flex/grid props |
| Radius | `rounded`, `rounded-lg`, `rounded-full` | wgpu corner radius |
| Shadow | `shadow-sm`, `shadow-md`, `shadow-lg` | wgpu drop shadow pass |
| Opacity | `opacity-50`, `hover:opacity-100` | wgpu alpha |
| State | `hover:bg-accent`, `focus:ring-2`, `disabled:opacity-50` | event-driven re-render |

### 14.1 Theming (`forge.toml`)

```toml
[theme]
radius = "0.5rem"

[theme.colors.light]
background    = "#ffffff"
foreground    = "#0a0a0a"
primary       = "#18181b"
primary-fg    = "#fafafa"
muted         = "#f4f4f5"
muted-fg      = "#71717a"
accent        = "#f4f4f5"
destructive   = "#ef4444"
border        = "#e4e4e7"

[theme.colors.dark]
background    = "#09090b"
foreground    = "#fafafa"
primary       = "#fafafa"
primary-fg    = "#18181b"
muted         = "#27272a"
muted-fg      = "#a1a1aa"
accent        = "#27272a"
destructive   = "#7f1d1d"
border        = "#27272a"
```

---

## 15. Error Boundaries — `@catch`

```atom
@catch(as: error) {
  @fill(fallback) {
    @use('forge-ui/alert', { variant: "destructive" }) {
      @fill(title) { Something went wrong }
      @fill(body)  { {{ error.message }} }
      @fill(action) {
        @button("Retry")  { @on(press: error.reset()) }
        @button("Report") { @on(press: report_error(error)) }
      }
    }
  }

  {{-- protected subtree --}}
  @!use('components/complex-chart', { data: chart_data })
}
```

`@catch` wraps a subtree. Any `RenderError` or Rust panic is caught, the fallback is shown, and `error.reset()` re-renders the subtree from scratch. Errors propagate upward through nested `@catch` boundaries if unhandled.

---

## 16. Computed Properties — `@computed`

```atom
@store(cart)

{{-- Recomputes whenever cart.items changes --}}
@computed(subtotal = cart.items | sum(attribute="price"))
@computed(tax      = subtotal * 0.08)
@computed(total    = subtotal + tax)

@vstack(class: "gap-2") {
  @text("Subtotal: {{ subtotal | currency }}")
  @text("Tax (8%): {{ tax | currency }}")
  @text("Total: {{ total | currency }}", class: "font-bold text-lg")
}
```

`@computed` is memoised — the expression is only re-evaluated when at least one of its read signals has a new value. Unlike `@let`, which evaluates once at render time, `@computed` participates in the reactive graph.

---

## 17. Full Screen Example

```atom
{{-- screens/users/$id.atom --}}
@store(users)
@query(get_user, { id: $route.params.id }, as: user_query)
@mutation(update_user, invalidates: ["get_user", "list_users"], as: update)

@on_mount({ users.set_active_id($route.params.id); })
@on_unmount({ users.clear_active_id(); })

@switch(user_query.status) {
  @case("loading") {
    @vstack(class: "flex-1 items-center justify-center") {
      @!use('forge-ui/skeleton', { class: "w-full h-48 rounded-xl" })
    }
  }

  @case("error") {
    @!use('forge-ui/alert', { variant: "destructive" }) {
      @fill(title) { Could not load user }
      @fill(body)  { {{ user_query.error.message }} }
      @fill(action) {
        @button("Retry") { @on(press: user_query.refetch()) }
      }
    }
  }

  @case("success") {
    @let(user = user_query.data)
    @let(editing = false)

    @vstack(class: "p-6 gap-6 max-w-2xl mx-auto") {

      {{-- Header --}}
      @hstack(class: "items-center gap-4") {
        @!use('forge-ui/avatar', {
          src:      user.avatar_url,
          fallback: user.name,
          class:    "h-16 w-16"
        })
        @vstack(class: "gap-1") {
          @text(user.name,  class: "text-2xl font-bold")
          @text(user.email, class: "text-sm text-muted-foreground")
          @!use('forge-ui/badge', { label: user.role, variant: user.role })
        }
        @spacer
        @hstack(class: "gap-2") {
          @button("Edit") {
            @on(press: @set(editing = true))
            @attr(disabled: editing)
          }
          @!use('forge-ui/button', { variant: "destructive", size: "sm" }) {
            @on(press: confirm_delete(user.id))
            Delete
          }
        }
      }

      {{-- Edit form --}}
      @if(editing) {
        @form(UpdateUserForm, as: form) {
          @use('forge-ui/card') {
            @fill(header) { Edit Profile }
            @fill(body) {
              @vstack(class: "gap-4") {
                @!use('forge-ui/input', { label: "Name",  @bind(value: user.name)  })
                @!use('forge-ui/input', { label: "Email", @bind(value: user.email) })
                @!use('forge-ui/select', {
                  label:   "Role",
                  options: ["admin", "user", "guest"],
                  @bind(value: user.role)
                })
              }
            }
            @fill(footer) {
              @hstack(class: "gap-2 justify-end") {
                @button("Cancel", variant: "outline") {
                  @on(press: @set(editing = false))
                }
                @button("Save Changes") {
                  @attr(disabled: update.is_loading || !form.is_valid)
                  @on(press: update.mutate(user))
                }
              }
            }
          }
        }
      }

      {{-- Activity feed --}}
      @!use('components/activity-feed', { user_id: user.id })
    }
  }
}
```

---

## 18. Signals and Reactivity

Atom Forge's reactive core is a fine-grained signal graph — similar to SolidJS signals and Vue's `ref`/`computed`. Every piece of reactive state is a `Signal<T>`, and every derived value is an `Effect` or `Computed<T>`.

### 18.1 Signal Primitives

```rust
// In a store — field-level signal tracking
#[forge_store("counter")]
pub struct CounterStore {
    pub count: i32,                         // Signal<i32>
    pub label: String,                      // Signal<String>
}

impl CounterStore {
    #[computed]
    pub fn doubled(&self) -> i32 {          // Computed<i32> — memoised
        self.count * 2
    }
}
```

### 18.2 Template-Level Reactivity

```atom
@store(counter)

{{-- Re-renders only this text when count changes --}}
@text("Count: {{ counter.count }}")
@text("Doubled: {{ counter.doubled() }}")

{{-- @computed at template scope --}}
@computed(is_high = counter.count > 100)
@if(is_high) {
  @!use('forge-ui/badge', { label: "High!", variant: "destructive" })
}
```

### 18.3 `@bind`, `@attr`, `@on`, `@set`

These four directives are the core event/binding primitives:

| Directive | Purpose |
|---|---|
| `@bind(value: expr)` | Two-way binding — reads and writes the signal |
| `@attr(key: expr)` | One-way prop binding — evaluates reactively |
| `@on(event: handler())` | Event handler — fires on user interaction |
| `@set(var = expr)` | Inline state mutation without a store action |

```atom
@let(open = false)

@button("Toggle") {
  @on(press: @set(open = !open))
}

@if(open) {
  @!use('forge-ui/input', {
    @bind(value: search_text),
    @attr(placeholder: "Search…"),
    @attr(disabled: is_loading),
    @on(change: handle_search($event)),
    @on(keydown.enter: submit_search())
  })
}
```

### 18.4 Effects

```rust
impl DashboardStore {
    #[forge_task]
    pub async fn refresh_on_focus(&self) {
        // Runs whenever the window gains focus
        self.data.refetch().await;
    }
}
```

---

## 19. Navigation Guards

Guards control whether a route transition can proceed, redirect, or be denied — analogous to Vue Router's `beforeEach` guard.

### 19.1 Defining a Guard

```rust
// src/stores/auth_store.rs — the guard lives next to the state it protects
#[forge_guard]
pub async fn require_auth(route: &RouteParams) -> GuardResult {
    let auth = AuthStore::current();
    if auth.is_logged_in() {
        GuardResult::Allow
    } else {
        GuardResult::Redirect("/login".into())
    }
}

#[forge_guard]
pub async fn require_admin(route: &RouteParams) -> GuardResult {
    let auth = AuthStore::current();
    if auth.current_user.as_ref().map_or(false, |u| u.role == "admin") {
        GuardResult::Allow
    } else {
        GuardResult::Deny   // 403 — renders the error boundary
    }
}
```

`GuardResult` has three variants:

- `Allow` — proceed to the route
- `Redirect(path)` — navigate to `path` instead
- `Deny` — block navigation and render the nearest `@catch` boundary

### 19.2 Attaching Guards to Routes

```atom
{{-- screens/settings/__layout.atom --}}
@guard(require_auth)

@vstack(class: "flex-1") {
  @!use('components/settings-nav')
  @outlet
}
```

```atom
{{-- screens/admin/__layout.atom --}}
@guard(require_auth)
@guard(require_admin)

@outlet
```

Guards run in declaration order. If any guard does not return `Allow`, subsequent guards are skipped.

---

## 20. DevTools

Forge ships a built-in developer overlay — enabled automatically in `forge dev`, disabled in release builds. Toggle with `Ctrl+Shift+D`.

### 20.1 Signal Inspector

The signal inspector shows the live reactive graph: every `Signal`, `Computed`, and `Effect` currently active, their current values, and how many widgets depend on each.

### 20.2 Widget Tree Inspector

Inspect the widget tree like browser DevTools. Click any widget to highlight it in the viewport and see:

- Layout box (taffy node): `x, y, width, height`
- Applied class tokens
- Props values

### 20.3 Query DevTools

Track every active `@query` and `@mutation`:

- Status (`loading | success | error | stale`)
- Last fetched timestamp
- Cached data
- "Refetch" button to force a reload

### 20.4 Store DevTools

Time-travel debugging for stores. Every action that mutates state is recorded. Use the slider to replay state transitions and see how the UI responds.

### 20.5 Enabling in Production (Opt-in)

```toml
# forge.toml
[devtools]
enabled = true       # allow devtools overlay in release builds
password = "secret"  # require password to open overlay
```

---

## 21. Testing

`forge-test` provides testing infrastructure: `TestDatabase`, snapshot assertions, and `#[forge_test]` / `#[forge_e2e]` proc macros.

### 21.1 Store Unit Tests

```rust
// tests/stores/counter_test.rs
#[forge_test]
async fn test_counter_increment() {
    let store = CounterStore::default();
    assert_eq!(store.count, 0);
    store.increment();
    assert_eq!(store.count, 1);
    assert_eq!(store.doubled(), 2);
}
```

### 21.2 Query Tests with `TestDatabase`

```rust
// tests/queries/users_test.rs
#[forge_test]
async fn test_list_users_pagination() {
    let db = TestDatabase::new().await;  // in-memory SQLite, runs migrations
    db.seed::<UserSeeder>().await;

    let page1 = list_users(1, None).await.unwrap();
    assert_eq!(page1.items.len(), 20);
    assert_eq!(page1.total, 50);

    let page2 = list_users(2, None).await.unwrap();
    assert_eq!(page2.items.len(), 20);
}
```

### 21.3 Component Render Tests with Snapshots

```rust
// tests/components/user_card_test.rs
#[forge_test]
async fn test_user_card_renders() {
    let user = User { name: "Alice".into(), role: "admin".into(), .. };
    let output = render_component("components/user-card", props!{ user }).await;

    // Uses insta-style snapshot testing
    assert_snapshot!(output);
}
```

### 21.4 End-to-End Tests

```rust
// tests/e2e/login_test.rs
#[forge_e2e]
async fn test_login_flow(app: &mut ForgeTestApp) {
    app.navigate("/login").await;

    app.find("input[label='Email']").type_text("alice@example.com").await;
    app.find("input[label='Password']").type_text("password123").await;
    app.find("button[text='Sign In']").click().await;

    app.wait_for_navigate("/dashboard").await;
    app.assert_text("Welcome, Alice");
}
```

Run tests with:

```bash
cargo test                         # all unit + query tests
cargo test --test e2e              # e2e suite only
forge test                         # all tests via forge CLI
forge test --watch                 # re-run on file change
forge test --update-snapshots      # approve new/changed snapshots
```

---

## 22. CLI — `forge`

```bash
# Project
forge new my-app              # scaffold a new project
forge dev                     # run with hot-reload
forge build                   # release binary
forge build --target windows  # cross-compile

# Database
forge db generate             # generate migration from schema diff
forge db migrate              # apply pending migrations
forge db rollback             # roll back last migration
forge db seed                 # run seed files
forge db seed users           # run specific seed
forge db seed --reset         # truncate then seed
forge db studio               # open built-in DB viewer UI

# Components
forge add button              # install a Forge UI component
forge add data-table dialog   # install multiple at once
forge list                    # list all available Forge UI components

# Code generation
forge generate screen users   # scaffold screens/users/index.atom
forge generate store cart     # scaffold src/stores/cart_store.rs
forge generate query products # scaffold src/queries/products.rs
forge generate form create-user # scaffold src/forms/create_user.rs
```

---

## 23. Distribution

```toml
# forge.toml
[app]
name    = "My App"
version = "1.0.0"
id      = "com.example.myapp"
icon    = "assets/icon.png"

[window]
width       = 1200
height      = 800
resizable   = true
decorations = true

[build.windows]
target    = "x86_64-pc-windows-gnu"
installer = true    # generates NSIS installer

[build.macos]
target  = "aarch64-apple-darwin"
bundle  = "app"     # generates .app bundle + optional .dmg

[build.linux]
target  = "x86_64-unknown-linux-gnu"
bundle  = ["appimage", "deb"]
```

`forge build` produces a single self-contained binary per platform. All assets, templates, and the Forge UI component library are embedded at compile time via `include_dir!`. No runtime dependencies.

---

## 24. Why Atom Forge

Every concept in Atom Forge maps to something developers already know. The template engine is Atom Engine v5 — a production-grade Tera wrapper with a component model developers already understand from React and Vue. The stores mirror Pinia. The query/mutation lifecycle mirrors TanStack Query. Lifecycle hooks mirror Vue. The styling tokens mirror Tailwind. The component library mirrors shadcn. The database layer mirrors Drizzle.

There is no new mental model to learn. The framework is the combination, not the invention.

The entire stack is pure Rust: type-safe from schema to screen, no JavaScript runtime, no garbage collector, no WebView. Cold start under 5 ms. Binary under 20 MB. Ships as a single executable on Windows, macOS, and Linux.
