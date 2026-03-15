# Atom Forge — Upgrade & Modernisation Plan

> Status legend: `[ ]` not started · `[~]` in progress · `[x]` done
> Priority: **P0** = blocking · **P1** = must-do · **P2** = important · **P3** = polish

---

## Upgrade 1 — Fix Template Syntax in CLI Generators (P0)

> **Critical bug.** Every `forge new`, `forge generate screen`, and `forge generate component`
> produces XML-style templates that do not match the `@directive{}` syntax defined in the proposal
> and understood by Atom Engine. This breaks every scaffolded project out of the box.

### 1.1 `forge new` — `create_project` function

- [ ] Replace `index.atom` scaffold content:
  ```atom
  {{-- screens/index.atom --}}
  @vstack(class: "flex-1 items-center justify-center") {
    @text("Welcome to {{ app.name }}!", class: "text-2xl font-bold")
  }
  ```
- [ ] Replace `__root.atom` scaffold (add root layout file):
  ```atom
  {{-- screens/__root.atom --}}
  @vstack(class: "flex-1") {
    @outlet
  }
  ```
- [ ] Fix `main.rs` scaffold to use `AtomForge::new().run().await` pattern (not raw WidgetTree)
- [ ] Fix `Cargo.toml` scaffold — use `atom-forge` as the single dependency (facade crate)

### 1.2 `forge generate screen <name>`

- [ ] Replace XML scaffold with `@directive{}` format:
  ```atom
  {{-- screens/{{ name }}/index.atom --}}
  @vstack(class: "p-6 gap-4") {
    @text("{{ Name }}", class: "text-2xl font-bold")
  }
  ```
- [ ] Generate into `screens/` at project root, not `src/screens/`
- [ ] Support nested screen generation: `forge generate screen users/detail` → `screens/users/detail.atom`

### 1.3 `forge generate component <name>`

- [ ] Replace XML scaffold with `@directive{}` format:
  ```atom
  {{-- components/{{ name }}.atom --}}
  @props({ class: String = "" })

  @vstack(class: "{{ class }}") {
    @slot
  }
  ```
- [ ] Generate into `components/` at project root, not `src/components/`

### 1.4 `forge generate store <name>`

- [ ] Replace hand-rolled struct with `#[forge_store]` macro pattern:
  ```rust
  // src/stores/{{ name }}_store.rs
  use atom_forge_runtime::prelude::*;

  #[forge_store("{{ name }}")]
  pub struct {{ Name }}Store {
      // Add your state fields here
  }

  impl {{ Name }}Store {
      // Add getters and actions here
  }
  ```

### 1.5 `forge generate query <name>`

- [ ] Replace hand-rolled struct with `#[forge_query]` macro pattern:
  ```rust
  // src/queries/{{ name }}.rs
  use atom_forge_runtime::prelude::*;

  #[forge_query]
  pub async fn {{ name }}() -> Result<serde_json::Value, DbError> {
      todo!()
  }
  ```

### 1.6 `forge generate form <name>`

- [ ] Replace hand-rolled struct with `#[forge_form]` macro pattern:
  ```rust
  // src/forms/{{ name }}.rs
  use atom_forge_runtime::prelude::*;

  #[forge_form]
  pub struct {{ Name }}Form {
      // Add your form fields with #[validate(...)] attributes
  }
  ```

---

## Upgrade 2 — Unify Crate Naming to `forge-*` (P1)

> Current workspace has a split: `atom-forge-runtime`, `atom-forge-templates` use the `atom-forge-`
> prefix while all other crates use `forge-`. Standardise to `forge-*` everywhere.

### 2.1 Rename crates

- [ ] `atom-forge-runtime`   → `forge-runtime`
- [ ] `atom-forge-templates` → `forge-templates`

### 2.2 Update `Cargo.toml` workspace

- [ ] Update `[workspace] members` array
- [ ] Update `[workspace.dependencies]` keys
- [ ] Update `path` references in all dependent crates
- [ ] Update all `use atom_forge_runtime::` imports across every `.rs` file → `use forge_runtime::`
- [ ] Update all `use atom_forge_templates::` imports → `use forge_templates::`

### 2.3 Update examples

- [ ] `examples/todo-app/Cargo.toml` — update dependency names
- [ ] `examples/auth-app/Cargo.toml` — update dependency names
- [ ] `examples/pos-app/Cargo.toml` — update dependency names
- [ ] Update all `use atom_forge_*` imports in example `src/` files

### 2.4 Rename crate directories

- [ ] `crates/atom-forge-runtime/`   → `crates/forge-runtime/`
- [ ] `crates/atom-forge-templates/` → `crates/forge-templates/`

### 2.5 Publish-facing: rename `forge-forms` to `forge-form`

- [ ] Rename crate `forge-forms` → `forge-form` (singular, consistent with `forge-db`, `forge-animate`)
- [ ] Update workspace members and all references

---

## Upgrade 3 — Add Missing Crates: `forge-macros` and `forge-core` (P1)

> Proc macros must live in their own `proc-macro = true` crate to avoid circular dependencies.
> Shared types used across all crates should live in a zero-dependency `forge-core`.

### 3.1 Create `crates/forge-core/`

- [ ] Add `crates/forge-core/Cargo.toml` with no forge internal dependencies
- [ ] Move shared public types into `forge-core`:
  - [ ] `RouteParams`, `LoaderError`, `GuardResult`
  - [ ] `DbError`, `ValidationError`
  - [ ] `QueryStatus` enum (`Loading | Error | Success | Stale`)
  - [ ] `TaskStatus` enum (`Idle | Running | Complete | Error`)
  - [ ] `NetworkStatus` enum
  - [ ] `ForgeError` top-level error enum
- [ ] Add `forge-core` as a dependency in every other forge crate

### 3.2 Create `crates/forge-macros/`

- [ ] Add `crates/forge-macros/Cargo.toml` with `proc-macro = true`
- [ ] Add dependencies: `syn`, `quote`, `proc-macro2`
- [ ] Move / implement all proc macros here:
  - [ ] `#[forge_store("name")]` — reactive state container
  - [ ] `#[forge_query]` / `#[forge_mutation]` — async query/mutation wrappers
  - [ ] `#[forge_subscription]` — stream-backed subscription
  - [ ] `#[forge_form]` — form state + validation scaffolding
  - [ ] `#[forge_validator]` — async custom validator fn
  - [ ] `#[forge_seed]` — database seed fn
  - [ ] `#[forge_task]` — background task fn
  - [ ] `#[forge_animation("name")]` — named keyframe definition
  - [ ] `#[forge_painter("name")]` — canvas painter registration
  - [ ] `#[forge_guard]` — navigation guard fn
  - [ ] `#[forge_plugin]` — plugin struct marker
  - [ ] `#[forge_test]` — test attribute (sets up runtime + TestDatabase)
  - [ ] `#[forge_e2e]` — end-to-end test attribute
  - [ ] `#[forge_loader]` — route loader fn
- [ ] Add `forge-macros` re-export through `forge-runtime` prelude

### 3.3 Update workspace

- [ ] Add `forge-core` and `forge-macros` to `[workspace] members`
- [ ] Add both as `[workspace.dependencies]`

---

## Upgrade 4 — Fix `screens/` Project Structure (P1)

> The proposal shows `screens/` and `components/` at project root (matching TanStack Start).
> The CLI scaffolds them under `src/`. Align implementation with spec.

### 4.1 Fix `create_project` directory scaffold

- [ ] Remove creation of `src/screens/`, `src/components/`, `src/stores/`, `src/queries/`
- [ ] Create directories at the correct locations:
  ```
  my-app/
    src/
      stores/
      queries/
      forms/
      tasks/
      animations/
      db/
        schema.rs
        seeds/
        migrations/
      i18n/
      main.rs
    screens/           ← at root, not src/screens/
    components/        ← at root, not src/components/
    assets/
      fonts/
      icons/
    tests/
    forge.toml
    Cargo.toml
  ```

### 4.2 Fix all `generate_*` path resolution

- [ ] `generate_screen` — write to `screens/` (root-relative)
- [ ] `generate_component` — write to `components/` (root-relative)
- [ ] `generate_store` — write to `src/stores/` (correct)
- [ ] `generate_query` — write to `src/queries/` (correct)
- [ ] `generate_form` — write to `src/forms/` (correct)
- [ ] `generate_migration` — write to `src/db/migrations/` (not `migrations/` at root)

### 4.3 Update `AtomForge` builder defaults

- [ ] Default `.screens("screens/")` path must resolve relative to project root
- [ ] Default `.components("components/")` path must resolve relative to project root

---

## Upgrade 5 — Dependency Version Upgrades (P1)

> Several core dependencies have had major releases since the initial pinned versions.
> These contain breaking API changes that need to be addressed in the runtime.

### 5.1 `taffy` `0.3` → `0.7`

- [ ] Update `Cargo.toml`: `taffy = { version = "0.7", features = ["grid"] }`
- [ ] Update `forge-runtime` layout code — `taffy` 0.5+ changed `Size`, `Rect`, node creation API
- [ ] Update `tokens.rs` spacing/size token resolver to new taffy types
- [ ] Re-run render benchmarks after upgrade

### 5.2 `wgpu` `0.19` → `22`

- [ ] Update `Cargo.toml`: `wgpu = "22"`
- [ ] Update `renderer.rs` — `wgpu` 0.20+ changed `Device::create_*` ergonomics, surface config
- [ ] Update `canvas.rs` — `PaintContext` draw calls that wrap wgpu commands
- [ ] Update `window.rs` — wgpu surface + winit integration
- [ ] Re-run GPU render tests after upgrade

### 5.3 `winit` `0.29` → `0.30`

- [ ] Update `Cargo.toml`: `winit = "0.30"`
- [ ] Rewrite `window.rs` event loop — `winit` 0.30 replaced `EventLoop::run` with
  `ApplicationHandler` trait (breaking change requiring full event loop rewrite)
- [ ] Update `@on_window_focus` / `@on_window_blur` hooks to new event model
- [ ] Update multi-window support to new `ActiveEventLoop` API

### 5.4 `cosmic-text` `0.11` → `0.12`

- [ ] Update `Cargo.toml`: `cosmic-text = "0.12"`
- [ ] Update `renderer.rs` text shaping calls to new API

### 5.5 `sqlx` `0.7` → `0.8`

- [ ] Update `Cargo.toml`: `sqlx = { version = "0.8", features = ["sqlite", "runtime-tokio", "migrate"] }`
- [ ] Update `forge-db` query builder — `sqlx` 0.8 has updated `FromRow` and executor API
- [ ] Update `TestDatabase` to use `sqlx` 0.8 in-memory connection pool API
- [ ] Verify `RETURNING` clause support improvements in `insert` / `update`

### 5.6 Minor updates

- [ ] `tower-lsp = "0.20"` → check for `0.21+` (LSP spec alignment)
- [ ] `insta = "1.38"` → `"1.40+"` (new snapshot format options)
- [ ] `clap = "4.5"` → `"4.5+"` (latest patch)

---

## Upgrade 6 — Fix `forge.toml` Schema (P1)

> Root `forge.toml` uses `[package]` which collides with Cargo terminology and is confusing.
> Standardise the schema and align with `forge.example.toml`.

### 6.1 Rename `[package]` → `[app]`

- [ ] Update `forge.toml` root:
  ```toml
  [app]
  name    = "My App"
  version = "0.1.0"
  id      = "com.example.myapp"     # bundle identifier (new)
  icon    = "assets/icon.png"
  ```
- [ ] Update `ForgeConfig` Rust struct in `crates/forge-cli/src/config.rs`
- [ ] Update all code that reads `config.package.*` → `config.app.*`
- [ ] Update `forge.example.toml` to use `[app]`

### 6.2 Add missing `forge.toml` sections to example and parser

- [ ] `[window]` — default window configuration:
  ```toml
  [window]
  title      = "My App"
  width      = 1280
  height     = 800
  min_width  = 800
  min_height = 600
  resizable  = true
  decorations = true
  transparent = false
  ```
- [ ] `[logging]` — structured logging config:
  ```toml
  [logging]
  level  = "info"           # trace | debug | info | warn | error
  format = "pretty"         # pretty | json
  output = "stderr"         # stderr | file
  file   = "logs/app.log"   # used when output = "file"
  ```
- [ ] `[sync]` — offline sync config:
  ```toml
  [sync]
  retry_strategy = "exponential"   # exponential | linear | none
  max_retries    = 5
  conflict_policy = "last-write-wins"
  ```
- [ ] `[update]` — already in root forge.toml, add to example:
  ```toml
  [update]
  url        = "https://releases.myapp.com"
  auto_check = true
  interval   = "24h"
  ```
- [ ] Parse all new sections in `ForgeConfig` with `serde` + proper defaults

### 6.3 Validate `forge.toml` on `forge check`

- [ ] Add JSON Schema for `forge.toml` (used by `forge-ls` for editor completions)
- [ ] `forge check` must validate `forge.toml` against schema and report errors with line numbers

---

## Upgrade 7 — Split `forge-runtime` into Focused Modules (P2)

> `crates/forge-runtime/src/lib.rs` currently has 30 modules in one crate.
> OS-integration, devtools, and optional features should be separated.

### 7.1 Create `crates/forge-native/`

Move OS-integration modules out of `forge-runtime`:

- [ ] `clipboard.rs` → `forge-native`
- [ ] `shortcuts.rs` → `forge-native`
- [ ] `notifications.rs` → `forge-native`
- [ ] `ipc.rs` → `forge-native`
- [ ] `window_decorations.rs` → `forge-native`
- [ ] `print.rs` → `forge-native`
- [ ] `pdf.rs` → `forge-native`
- [ ] Add `forge-native` to workspace and as optional dep of `forge-runtime`

### 7.2 Create `crates/forge-devtools/`

- [ ] `devtools.rs` → `forge-devtools` (dev-only, not compiled in release)
- [ ] Gate `forge-devtools` behind `cfg(debug_assertions)` or a `devtools` feature flag
- [ ] Move DevTools overlay, widget inspector, store panel, query panel, perf panel here

### 7.3 Create `crates/forge-sync/`

- [ ] `offline.rs` → `forge-sync`
- [ ] Implement `[sync]` config section parsing
- [ ] Implement conflict resolver hooks

### 7.4 Keep in `forge-runtime` (core only)

- `signals`, `computed`, `widget`, `renderer`, `theme`, `tokens`
- `lifecycle`, `error`, `store`, `plugin`
- `window`, `canvas`, `dragdrop`
- `accessibility`, `observability`
- `tasks`, `i18n` (as thin wrappers — full impl in plugins)

---

## Upgrade 8 — Add Missing Proposal Sections (P1)

> The proposal is missing documentation for several implemented features.

### 8.1 Add § Signals & Reactivity

- [ ] Document `Signal<T>` — creation, reading, writing
- [ ] Document `Computed<T>` — memoisation, dependency tracking
- [ ] Document `Effect` — side-effect scheduling
- [ ] Document `@computed` directive with full example
- [ ] Document fine-grained re-render: only subtrees with stale signals re-render
- [ ] Add diagram: signal graph → dirty-flag propagation → partial re-render

### 8.2 Add § Navigation Guards

- [ ] Document `#[forge_guard]` proc macro
- [ ] Document `GuardResult` enum: `Allow | Redirect(path) | Deny`
- [ ] Show guard usage example:
  ```rust
  #[forge_guard]
  pub async fn require_auth(ctx: &RouteContext) -> GuardResult {
      if ctx.store::<UserStore>().current_user.is_none() {
          GuardResult::Redirect("/login".into())
      } else {
          GuardResult::Allow
      }
  }
  ```
- [ ] Document attaching guards to screens via `forge.toml` or screen-level attribute

### 8.3 Add § `@bind`, `@attr`, `@on`, `@set` Directive Reference

- [ ] Document `@bind(value: expr)` — two-way reactive binding
- [ ] Document `@on(event: handler)` — event handler attachment
- [ ] Document `@attr(prop: expr)` — one-way attribute binding (replaces `disabled: editing`)
- [ ] Document `@set(var = expr)` — inline local state mutation
- [ ] Add to directive reference table in § 3

### 8.4 Add § DevTools Overlay

- [ ] Document `Ctrl+Shift+D` toggle
- [ ] Document widget inspector (hover-to-inspect, props/class/size panel)
- [ ] Document store panel (live state view + time-travel)
- [ ] Document query panel (status, cache TTL, last-fetched)
- [ ] Document performance panel (frame time graph, render count per widget)
- [ ] Document animation panel

### 8.5 Add § Testing — `forge-test`

- [ ] Document `TestDatabase` — in-memory SQLite with auto-migration
- [ ] Document `#[forge_test]` attribute — async test with runtime + DB
- [ ] Document `render_component("path", ctx)` → `WidgetTree`
- [ ] Document `assert_widget!` macro
- [ ] Document snapshot testing: `assert_snapshot!(tree)`
- [ ] Document `#[forge_e2e]` + interaction helpers (`app.click`, `app.type_text`, `app.wait_for`)
- [ ] Show complete test example for store, query, component, and e2e

### 8.6 Rewrite § 4 Architecture Diagram

- [ ] Redraw to include `forge-core`, `forge-macros`, `forge-native`, `forge-devtools`
- [ ] Show crate dependency arrows (not just layer boxes)
- [ ] Add `forge-sync` and `forge-observe` to diagram

### 8.7 Expand § 18 CLI — Add Missing Commands

- [ ] Add `forge check [--fix]`
- [ ] Add `forge lint [--fix]`
- [ ] Add `forge run`
- [ ] Add `forge generate migration <name>`
- [ ] Add `forge generate component <name>`
- [ ] Add `forge i18n <locale>`
- [ ] Fix `forge db:generate` → `forge db generate` (space, not colon) for consistency
  - Also apply to: `forge db migrate`, `forge db rollback`, `forge db seed`, `forge db studio`

---

## Upgrade 9 — CLI Command Naming: Colon → Space (P2)

> `forge db:generate` uses colon separators (npm-script style) but the rest of the CLI uses
> spaces. Standardise to space-separated subcommands.

- [ ] `forge db:generate`  → `forge db generate`
- [ ] `forge db:migrate`   → `forge db migrate`
- [ ] `forge db:rollback`  → `forge db rollback`
- [ ] `forge db:seed`      → `forge db seed`
- [ ] `forge db:studio`    → `forge db studio`
- [ ] Update `clap` command definitions: make `Db` a subcommand with its own `Subcommand` enum
- [ ] Update all documentation and proposal references
- [ ] Add backward-compatible aliases with deprecation warnings for the colon forms

---

## Upgrade 10 — `forge-ls` Rename and Completion (P3)

> `forge-ls` reads as the Unix `ls` command. Rename to `forge-lsp` for clarity.

- [ ] Rename crate directory: `crates/forge-ls/` → `crates/forge-lsp/`
- [ ] Update `Cargo.toml` crate name to `forge-lsp`
- [ ] Update binary name in `Cargo.toml`: `[[bin]] name = "forge-lsp"`
- [ ] Update workspace `Cargo.toml`
- [ ] Complete unfinished LSP features (from todo Phase 14.3):
  - [ ] Go to definition: `@store(name)` → store struct file
  - [ ] Go to definition: `@query(fn)` → query fn definition
  - [ ] Go to definition: `@!use('path')` → component `.atom` file
  - [ ] Rename symbol: rename store/query/component across all usages
  - [ ] Publish binary + integrate into VS Code extension `forge-vscode`

---

## Upgrade 11 — `atom-forge` Facade Crate (P2)

> Users should be able to depend on a single `atom-forge` crate that re-exports
> everything needed. Currently there is no such facade.

- [ ] Create `crates/atom-forge/` (the public-facing entry point)
- [ ] Re-export from `atom-forge`:
  - `forge-runtime` (all public API)
  - `forge-macros` (all proc macros)
  - `forge-core` (error and type re-exports)
  - `forge-router` (router types)
  - `forge-db` (database layer)
  - `forge-form` (form types)
  - `forge-animate` (animation types)
  - `forge-ui` (component library)
- [ ] `use atom_forge::prelude::*` should bring everything needed into scope
- [ ] Update `forge new` scaffold to depend only on `atom-forge`, not individual crates
- [ ] Add `atom-forge` to workspace members

---

## Upgrade 12 — Workspace `Cargo.toml` Hygiene (P2)

- [ ] Replace `log` + `env_logger` with `tracing` + `tracing-subscriber` exclusively
  (both are currently present — `log` is redundant when `tracing` is used)
- [ ] Add `[profile.dev.package."*"]` optimisation for faster debug builds:
  ```toml
  [profile.dev.package."*"]
  opt-level = 2
  ```
- [ ] Add `codegen-units = 1` to release profile for better inlining:
  ```toml
  [profile.release]
  lto          = "thin"
  strip        = true
  codegen-units = 1
  ```
- [ ] Add `panic = "abort"` to release profile (reduces binary size):
  ```toml
  [profile.release]
  panic = "abort"
  ```
- [ ] Move `rusqlite` out of workspace deps — only `forge-db` uses it; declare there directly
- [ ] Add `opt-level = "z"` as a named `[profile.release-size]` profile for CI size checks

---

## Launch Readiness Checklist (Post-Upgrade)

- [ ] All 12 upgrades complete
- [ ] `forge new my-app && cd my-app && forge dev` runs without errors
- [ ] Generated `.atom` files use correct `@directive{}` syntax
- [ ] All crate names consistent under `forge-*`
- [ ] `forge-macros` provides all proc macros
- [ ] Dependency versions on latest stable releases
- [ ] `forge.toml` uses `[app]` section, passes schema validation
- [ ] Proposal updated with signals, guards, bind/attr/on, devtools, testing sections
- [ ] `forge db generate` (space) accepted; colon form prints deprecation warning
- [ ] `forge-lsp` binary builds and VS Code extension picks it up
- [ ] `atom-forge` facade crate re-exports full public API
- [ ] All workspace `cargo test`, `cargo clippy`, `cargo fmt --check` pass clean
- [ ] Binary size < 20 MB on release build
- [ ] Cold start < 5 ms on mid-range hardware