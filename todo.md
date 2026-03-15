# Atom Forge — Comprehensive Build Plan

> Status legend: `[ ]` not started · `[~]` in progress · `[x]` done  
> Priority: **P0** = blocking · **P1** = launch · **P2** = post-launch · **P3** = polish

---

## Phase 0 — Repository Bootstrap

- [ ] Create `atom-forge` GitHub organisation
- [x] Scaffold workspace `Cargo.toml` with all member crates (16 crates: forge-core, forge-macros, forge-runtime, forge-native, forge-devtools, forge-sync, forge-templates, forge-ui, forge-db, forge-router, forge-animate, forge-form, forge-test, forge-lsp, forge-cli, atom-forge facade)
- [x] Create `forge.toml` schema — `[app]`, `[window]`, `[tray]`, `[update]`, `[logging]`, `[sync]`, `[theme]`, `[build.*]`, `[database.*]` sections with serde structs and defaults
- [x] Set up CI (GitHub Actions): `cargo check`, `cargo test`, `cargo clippy`, `cargo fmt --check`
- [x] Set up code coverage reporting (cargo-llvm-cov → codecov)
- [x] Configure Dependabot for crate and action updates
- [x] Write `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`
- [x] Publish workspace to crates.io (dry run passes clean before any real publish)

---

## Phase 1 — Atom Engine Integration (P0)

> Depend on `atom-engine = "5"` from [github.com/ateeq1999/atom-engine](https://github.com/ateeq1999/atom-engine). Do not fork or re-implement.

### 1.1 Wrapper crate (`atom-forge-templates`)

- [x] Add `atom-engine = { version = "5", features = ["async", "parallel"] }` to `Cargo.toml`
- [x] Create `AtomTemplateEngine` — thin wrapper around `atom_engine::Atom`
- [x] Expose `add_disk(dir)`, `add_raw(name, src)`, `render(name, ctx)`, `render_async(name, ctx)`
- [x] Wire Atom Engine's `full_reload()` to the dev-mode file watcher (`FullReloader` in `forge-templates`)
- [x] Register forge-specific global functions (route helpers, store access stubs) via `engine.tera.register_function`
- [x] Register forge-specific filters (`currency`, `file_size`, `time_ago`) via `engine.tera.register_filter`
- [x] Write snapshot tests: every built-in Atom Engine directive renders correctly through the wrapper
- [x] Write snapshot tests: forge-specific filters produce expected output
- [ ] Confirm `atom-engine`'s `parallel` feature works for multi-screen pre-renders

### 1.2 `.atom` file format

- [ ] Define `.atom` MIME type and file association docs
- [ ] Document which Atom Engine directives are available in Forge context vs. web context
- [ ] Write VS Code syntax highlighting grammar (TextMate) for `.atom` files → `forge-vscode` extension
- [ ] Write Neovim Treesitter grammar for `.atom` files
- [ ] Register `.atom` in `forge-ls` (Language Server — Phase 14)

---

## Phase 2 — Forge Runtime Core (P0)

### 2.1 Widget tree

- [x] Define `Widget` enum: `Text`, `HStack`, `VStack`, `ZStack`, `Spacer`, `Button`, `Image`, `Canvas`, `Component`
- [x] Implement `WidgetTree` — result of rendering a `.atom` template against a context
- [x] Implement dirty-flag signal graph: `Signal<T>`, `Computed<T>`, `Effect`
- [x] Implement fine-grained re-render: only subtrees with stale signals re-render
- [x] Write unit tests for signal propagation and memo invalidation

### 2.2 Render pipeline

- [x] Integrate `taffy` for flexbox/grid layout (v0.7 — TaffyTree API, LengthPercentage types)
- [x] Integrate `wgpu` for GPU-accelerated draw calls (v22 — device init deferred to runtime)
- [x] Integrate `cosmic-text` for text shaping and rendering (v0.12 — Buffer/FontSystem API)
- [x] Integrate `winit` for windowing and OS event loop (v0.30 — ApplicationHandler model)
- [ ] Implement render pass: layout → paint → composite
- [ ] Implement damage regions: only re-paint dirty areas per frame
- [ ] Implement vsync / frame pacing
- [ ] Write render benchmarks (criterion): target 60 fps on a mid-range machine with 500 widgets

### 2.3 Design token resolver

- [x] Parse `class="..."` utility string into `StyleProps`
- [x] Implement spacing tokens (`p-*`, `m-*`, `gap-*`) → taffy `Rect<LengthPercentageAuto>`
- [x] Implement typography tokens (`text-*`, `font-*`) → cosmic-text config
- [x] Implement color tokens (`bg-*`, `text-*`, `border-*`) → theme lookup → RGBA
- [x] Implement size tokens (`w-*`, `h-*`, `max-w-*`, `min-h-*`) → taffy dimensions
- [x] Implement flex/grid tokens (`flex-1`, `items-*`, `justify-*`, `grid-cols-*`) → taffy props
- [x] Implement radius tokens (`rounded-*`) → wgpu corner radius
- [x] Implement shadow tokens (`shadow-*`) → wgpu shadow pass (token strings in `TokenResolver`; `Shadow` struct in `StyleProps`)
- [x] Implement state modifiers (`hover:*`, `focus:*`, `disabled:*`, `active:*`) → event-driven re-render
- [x] Implement opacity tokens (`opacity-*`) → wgpu alpha
- [x] Write token resolver tests: every token category → correct output struct

### 2.4 Theme system

- [x] Parse `[theme]` section of `forge.toml` into `ThemeConfig` struct (light/dark ColorPalette + radius + fonts)
- [x] Implement light/dark mode detection (OS preference — Windows registry, macOS `defaults`, Linux GTK_THEME)
- [x] Implement runtime theme switching via `ThemeManager::set_mode()` + `on_change()` callbacks
- [x] Implement CSS-variable-style resolution: `bg-background` → `theme.colors.current.background`

---

## Phase 3 — File-Based Router (P0)

- [x] Implement `screens/` directory watcher (dev mode: `notify` crate — `ScreensWatcher` + `watch_and_sync`)
- [x] Implement filename → route path mapping (TanStack Start conventions)
  - [x] `index.atom` → `/`
  - [x] `$param.atom` → `/:param` (dynamic segment)
  - [x] `__root.atom` → root layout
  - [x] `__layout.atom` → nested layout
  - [x] `[...rest].atom` → catch-all
- [x] Implement `RouteParams` struct injected into screen context
- [x] Implement `@outlet` directive — renders active child screen in layout
- [x] Implement `@navigate(path)` — programmatic navigation (`NavigateDirective::navigate(path)`)
- [x] Implement `@navigate.back()`, `@navigate.replace(path)`, `@navigate.forward()`
- [x] Implement navigation history stack
- [x] Implement `@loader` — data loading before screen renders (blocks on first load, background refresh)
- [x] Implement `@searchParams` — reactive URL search parameter binding
- [x] Implement parallel routes (named `@outlet(name:)` + `@sidebar/` file prefix convention)
- [x] Implement navigation guards (`#[forge_guard]` async fn returning `GuardResult`)
- [x] Write router tests: all filename patterns, navigation, back/forward, params

---

## Phase 4 — Store Layer (P0)

- [x] Implement `#[forge_store("name")]` proc macro
  - [x] Generates `{Name}Store` struct with reactive field wrappers
  - [x] Generates `{Name}StoreRef` for cross-store injection
  - [x] Registers store with global `StoreRegistry`
- [x] Implement `@store(name)` directive — injects store into template context
- [x] Implement getters: `pub fn foo(&self) -> T` — memoised, invalidated on state change
- [x] Implement actions: `pub fn / pub async fn` — mutates state, triggers re-render
- [x] Implement `persist = true` flag
  - [x] Serialise store to JSON on every mutation
  - [x] Write to platform app-data directory (`dirs` crate)
  - [x] Rehydrate on app startup before first render
- [x] Implement `#[inject_store]` field attribute for cross-store access (`Arc<OtherStore>`)
- [x] Implement store devtools API (used by Forge DevTools overlay — Phase 14)
- [x] Write store tests: state mutation, getter memo, persist round-trip, cross-store, async action

---

## Phase 5 — Query Layer (P0)

- [x] Implement `#[forge_query]` proc macro
  - [x] Wraps async fn in `QueryDef` with cache key derivation
  - [x] Registers with `QueryRegistry`
- [x] Implement `#[forge_mutation]` proc macro
  - [x] Proc macro attribute stub in `forge-macros`
  - [x] `invalidates: [...]` triggers cache invalidation on success (`MutationDef::invalidates`)
- [x] Implement `@query(fn, args, as: name)` directive (`QueryDirective` — `resolve_cached` + `execute`)
  - [x] Exposes `name.status` (`"loading"` | `"error"` | `"success"` | `"stale"`)
  - [x] Exposes `name.data`, `name.error`, `name.is_fetching`
  - [ ] `name.refetch()` (background re-execute)
  - [ ] Background refetch on window focus
  - [x] Stale-while-revalidate behaviour (`get_with_status` stale detection)
- [x] Implement `@mutation(fn, as: name)` directive (`MutationRegistry::mutate`)
  - [x] Exposes `name.is_loading`, `name.error`, `name.data`
  - [ ] Optimistic updates: `optimistic: { ... }` argument
- [x] Implement query cache: LRU with configurable TTL (`QueryCache` — evicts oldest on capacity)
- [x] Implement `#[forge_subscription]` proc macro → `Stream<Item = T>` (`SubscriptionContext`)
- [x] Implement `@subscribe(fn, args, as: name)` directive (`SubscriptionContext` state type)
- [x] Write query tests: loading states, cache invalidation, refetch, subscription, optimistic update

---

## Phase 6 — Database Layer — `forge-db` (P1)

- [x] Implement `table!` macro — generates typed table struct, column enum, `NewT`, `UpdateT` types
- [x] Implement query builder: `.where()`, `.order_by()`, `.limit()`, `.offset()`, `.paginate()`
- [x] Implement aggregates: `.count()`, `.sum()`, `.avg()`, `.min()`, `.max()`
- [x] Implement joins: `.join()`, `.left_join()`, `.inner_join()`
- [x] Implement insert: `.insert(new)`, `.insert_many(vec)`, `.on_conflict_ignore()`, `.on_conflict_update()`
- [x] Implement update: `.where().update(|row| ...)`
- [x] Implement delete: `.where().delete()`
- [x] Implement `.exists()` for async existence checks
- [x] Implement full-text search: `#[searchable]` column attribute → FTS5 (SQLite) / pg_trgm (PostgreSQL)
  - [x] `.search(query)`, `.highlight(col)`, `.rank_by_relevance()`
- [x] Implement real-time subscriptions: `.subscribe()` → `Stream<Item = Vec<T>>`
- [x] Implement migration generator: `forge db:generate` diffs schema vs. current DB → migration file
- [x] Implement migration runner: `forge db:migrate`, `forge db:rollback`
- [x] Implement `#[forge_seed]` proc macro + `forge db:seed` CLI command
- [x] Implement multi-database support: `#[forge_query(database = "name")]` + `forge.toml` `[database.*]`
- [x] Implement `forge db:studio` — built-in GUI database viewer screen
- [x] Implement `TestDatabase` — in-memory SQLite for use in query tests
- [x] Write forge-db tests: all CRUD operations, joins, FTS, pagination, migrations, seeds

---

## Phase 7 — Lifecycle Hooks (P0)

- [x] Implement `@on_mount({ ... })` — fires after screen enters widget tree
- [x] Implement `@on_update(dep, { ... })` — fires when watched dependency changes
- [x] Implement `@on_unmount({ ... })` — fires before screen leaves widget tree
- [x] Implement `LifecycleManager` — coordinates hook execution with render cycle
- [x] Ensure hooks execute after first paint (non-blocking mount)
- [x] Implement cleanup: `@on_unmount` always runs even on navigation error
- [x] Write lifecycle tests: mount order, update re-runs, unmount cleanup, async hooks

---

## Phase 8 — Forge UI Component Library (P1)

> Each component is an owned `.atom` file installable via `forge add <name>`.

### 8.1 Layout

- [x] `layout` — page shell with header/sidebar/content slots
- [x] `card` — container with header, body, footer slots
- [x] `separator` — horizontal/vertical rule
- [x] `scroll-area` — overflow scroll container

### 8.2 Typography

- [x] `heading` — h1–h6 with theme sizing
- [x] `text` — paragraph with variant prop
- [x] `badge` — small labelled chip
- [x] `code` — inline and block code display

### 8.3 Inputs

- [x] `button` — variants: default, outline, ghost, destructive, link; sizes: sm, md, lg, icon
- [x] `input` — text, email, password, number, search; label, error, touched props
- [x] `textarea` — multiline input with auto-resize
- [x] `select` — native and custom dropdown
- [x] `checkbox` — with indeterminate state
- [x] `radio-group` — radio button set
- [x] `switch` — toggle switch
- [x] `slider` — range input
- [x] `date-picker` — calendar popup
- [x] `color-picker` — colour wheel + hex input
- [x] `file-input` — drag-and-drop file upload

### 8.4 Feedback

- [x] `alert` — variants: info, success, warning, destructive
- [x] `toast` — transient notification (top-right stack)
- [x] `progress` — determinate and indeterminate bar
- [x] `spinner` — loading indicator (uses `@keyframe("spin")`)
- [x] `skeleton` — loading placeholder shape
- [x] `tooltip` — hover popover

### 8.5 Overlays

- [x] `dialog` — modal with title, body, footer slots
- [x] `sheet` — side-drawer (top/right/bottom/left)
- [x] `popover` — anchored floating panel
- [x] `context-menu` — right-click menu
- [x] `dropdown-menu` — button-anchored menu
- [x] `command` — command palette (⌘K)

### 8.6 Data Display

- [x] `avatar` — image with fallback initials
- [x] `data-table` — sortable, filterable, paginated table with row actions slot
- [x] `calendar` — month view with event markers
- [x] `chart` — line, bar, pie wrappers around a wgpu chart renderer
- [x] `tree` — recursive expandable tree view
- [x] `timeline` — vertical event list
- [x] `stat` — metric card with label and delta

### 8.7 Navigation

- [x] `tabs` — horizontal tab bar with panel slots
- [x] `breadcrumb` — navigation trail
- [x] `pagination` — page number controls
- [x] `sidebar` — collapsible nav sidebar
- [x] `menubar` — top menu bar with submenus

### 8.8 Per-component checklist (apply to every component above)

- [x] Props declaration with `@props`
- [x] Named slots documented
- [x] Default variant renders without errors
- [x] All variants snapshot-tested
- [x] Keyboard navigation implemented
- [x] AccessKit accessibility node registered
- [x] Documented in `forge list` output

---

## Phase 9 — Animation System (P1)

- [x] Create `forge-animate` crate
- [x] Implement `AnimationRuntime` — `Vec<ActiveAnimation>` ticked each frame via wgpu render loop
- [x] Implement linear interpolation for: `f32` (opacity, scale, rotation), `Vec2` (position), `Color`
- [x] Implement easing functions: `linear`, `ease-in`, `ease-out`, `ease-in-out`
- [x] Implement spring physics easing: `spring(mass, stiffness, damping)`
- [x] Implement `@transition(enter, exit, duration, easing)` directive
- [x] Implement `@animate(prop: expr, duration, easing)` directive
- [x] Implement `#[forge_animation("name")]` proc macro → `Keyframes` builder
- [x] Implement `@keyframe("name")` directive — applies named keyframe to parent widget
- [x] Implement `@stagger(delay)` directive — cascading entry delay for child list items
- [x] Write animation tests: interpolation correctness, deferred removal, stagger delay values

---

## Phase 10 — Form Validation (P0)

- [x] Create `forge-forms` crate
- [x] Implement `#[forge_form]` proc macro
  - [x] Proc macro attribute stub in `forge-macros`
  - [x] Generates `{Name}FormState` with per-field `FieldState<T>` (value, error, touched, dirty)
  - [x] Generates form-level `is_valid`, `is_submitting`, `errors: HashMap<&str, String>`
  - [x] Generates `submit(async_fn)` method
- [x] Implement built-in validators (derive attributes):
  - [x] `required`, `min_length`, `max_length`, `min`, `max`
  - [x] `email` (regex), `url`, `numeric`, `alpha`
  - [x] `matches = "other_field"` — cross-field equality
  - [x] `one_of = [...]` — enum-style
  - [x] `unique_in = "table.column"` — async DB check (stub)
  - [x] `custom = "fn_name"` — `#[forge_validator]` async fn
- [x] Implement validation trigger: per-field on blur, all fields on submit
- [x] Implement async validator debounce (300 ms default, configurable)
- [x] Implement `@form(FormStruct, as: name)` directive — `FormDirective::snapshot()` injects `FormContext` JSON
- [x] Implement `@bind(value: form.field.value)` integration — `BindDirective::on_change/on_blur/current_value`
- [x] Write form tests: sync validation, async validation, cross-field, submit lifecycle

---

## Phase 11 — Plugin System (P1)

- [x] Define `ForgePlugin` trait: `name() -> &str`, `install(&mut ForgeApp)`
- [x] Implement `ForgeApp` builder methods accessible in `install`:
  - [x] `register_store::<T>()`
  - [x] `register_directive(directive)`
  - [x] `register_helper(name, fn)`
  - [x] `register_filter(name, fn)`
  - [x] `on_screen_mount(fn)` / `on_screen_unmount(fn)`
  - [x] `provide_global(key, value)` — available in all templates via `__context`
- [x] Implement `.plugin(p)` builder on `AtomForge`
- [x] Implement plugin ordering (plugins installed in `.plugin()` call order via `Vec`)
- [x] Bundle first-party plugins:
  - [x] `forge-plugin-i18n` — internationalisation (see Phase 12; `I18nPlugin` in `plugin.rs`)
  - [x] `forge-plugin-sentry` — error reporting stub (`SentryPlugin` in `plugin.rs`)
  - [x] `forge-plugin-analytics` — screen tracking stub (`AnalyticsPlugin` in `plugin.rs`)
- [x] Write plugin tests: directive registration, store registration, lifecycle interceptors

---

## Phase 12 — Internationalisation — `forge-plugin-i18n` (P2)

- [x] Implement translation file format: TOML files in `src/i18n/{locale}.toml`
- [x] Implement `@t("key")` directive — looks up key in active locale, falls back to default locale
- [x] Implement `@t("key", { count: n })` — plural forms
- [x] Implement `@t("key", { name: "Alice" })` — interpolation
- [x] Implement locale detection (OS locale via `sys-locale` crate)
- [x] Implement runtime locale switching via `SettingsStore`
- [x] Implement `forge-plugin-i18n` plugin wrapping the above
- [x] Add `forge generate i18n en` CLI command — creates `src/i18n/en.toml` with all keys
- [x] Write i18n tests: key lookup, fallback, plural, interpolation

---

## Phase 13 — Error Boundaries (P0)

- [x] Implement `@catch(as: error)` directive
  - [x] Wraps subtree in a panic-catching render boundary
  - [x] On `RenderError` or Rust panic: shows `@fill(fallback)` content
  - [x] Exposes `error.message`, `error.stack`, `error.reset()`
  - [x] `error.reset()` re-renders subtree from scratch
- [x] Implement error propagation: inner `@catch` receives error first; if unhandled, outer `@catch` catches
- [x] Implement top-level implicit error boundary (prevents full app crash)
- [x] Write error boundary tests: panic recovery, reset, nested boundaries, propagation

---

## Phase 14 — Developer Tooling (P1/P3)

### 14.1 Hot reload (P1)

- [x] Integrate `notify` crate to watch `screens/`, `components/`, `src/`, `forge.toml`
- [x] On `.atom` change: dispatch `HotReloadAction::TemplateChanged` → re-render affected screens
- [x] On `.rs` change: dispatch `HotReloadAction::SourceChanged` → `cargo check` trigger
- [x] On `forge.toml` change: dispatch `HotReloadAction::ConfigChanged` → reload theme/config
- [x] `TypedHotReloader::watch_project()` watches all standard dirs; `start_background()` runs async poll loop
- [ ] Implement WebSocket-based reload signal (dev server → app window)

### 14.2 Forge DevTools overlay (P3)

- [x] Implement overlay toggle shortcut (`Ctrl+Shift+D`)
- [x] Widget inspector: hover to highlight widget, click to inspect props/class/size
- [x] Store panel: live view of all store state, with time-travel history
- [x] Query panel: all active queries, their status, cache TTL, last-fetched time
- [x] Performance panel: frame time graph, render count per widget
- [x] Animation panel: active animations, easing preview

### 14.3 Language Server — `forge-ls` (P3)

- [x] Implement LSP server for `.atom` files (tower-lsp)
- [x] Diagnostics: Atom Engine pre-processor errors with file+line attribution
- [x] Completions: directive names, prop keys, store fields, query names, filter names
- [x] Hover: prop type, store field type, filter documentation
- [ ] Go to definition: `@store(name)` → store struct, `@query(fn)` → query fn, `@!use('component')` → component file
- [ ] Rename symbol: rename store/query/component across all usages
- [ ] Publish `forge-ls` binary; integrate into VS Code extension

---

## Phase 15 — Testing Infrastructure — `forge-test` (P0)

- [x] Implement `TestDatabase` — in-memory SQLite with auto-migration from schema
- [~] Implement `#[forge_test]` attribute macro — sets up TestDatabase + runtime for async tests (stub in `forge-macros`)
- [x] Implement component render test helper: `render_component("path", json!({ ... })) → WidgetTree`
- [x] Implement `assert_widget!` macro: assert widget tree structure
- [x] Implement snapshot testing: `assert_snapshot!(widget_tree)` → `insta`-style approval files
- [x] Implement `#[forge_e2e]` attribute macro — spins up full app window in headless mode
- [x] Implement E2E interaction helpers: `app.click(selector)`, `app.type_text(selector, text)`, `app.wait_for(selector)`
- [ ] Implement E2E screenshot diffing
- [ ] Write `forge-test` documentation with examples for each test type

---

## Phase 16 — Background Tasks (P2)

- [x] Implement `#[forge_task]` proc macro — wraps async fn as a long-running background task; generates `<Name>Task::spawn(&queue)` companion struct
- [x] Implement `@task(fn, args, as: name)` directive
  - [x] Exposes `name.status` (`"idle"` | `"running"` | `"complete"` | `"error"`)
  - [x] Exposes `name.progress: f32`, `name.message: String`, `name.result`, `name.error`
  - [x] Exposes `name.cancel()`, `name.pause()`, `name.resume()`
- [x] Implement task progress reporting: `task.report_progress(0.5, "Halfway done")`
- [x] Implement task cancellation via `CancellationToken`
- [x] Implement task queue: max concurrent tasks (configurable in `forge.toml`)
- [x] Write task tests: progress, cancellation, error, queue throttling

---

## Phase 17 — Multi-Window and System Tray (P1)

- [x] Implement `forge.open_window(config)` — `WindowController::open_window` dispatches focus hooks
- [x] Implement `WindowConfig`: title, size, position, resizable, decorations, transparent, always_on_top
- [x] Implement `forge.close_window(id)` — `WindowController::close_window` dispatches blur/close hooks
- [x] Implement `@on_window_focus` / `@on_window_blur` lifecycle hooks (`WindowHooks::on_focus/on_blur`)
- [x] Implement system tray icon (`SystemTray` builder: icon, tooltip, menu items, dividers, on_click)
  - [x] `forge.toml` `[tray]` section: icon path, tooltip
  - [x] Tray context menu (`TrayMenuItem` with id/label/enabled/divider)
  - [ ] `@on_tray_click` hook (runtime wire-up pending)
- [x] Implement `forge.hide_to_tray()` / `forge.show_from_tray()` (`TrayManager`)
- [x] Write multi-window tests: open/close, focus events, tray show/hide

---

## Phase 18 — Accessibility (P1)

- [x] Integrate `accesskit` crate
- [x] Map every Forge UI widget to an AccessKit node:
  - [x] `button` → `Role::Button` with label
  - [x] `input` → `Role::TextInput` with label
  - [x] `checkbox` → `Role::CheckBox` with checked state
  - [x] `select` → `Role::ComboBox` with options
  - [x] `data-table` → `Role::Grid` with row/cell structure
  - [x] `dialog` → `Role::Dialog` with focus trap
- [x] Implement focus management: tab order, focus ring rendering
- [x] Implement keyboard navigation: Enter/Space on buttons, Arrow keys on lists/menus
- [x] Implement `@aria(label: "...", role: "...", description: "...")` directive for custom widgets
- [x] Implement focus trap for modal dialogs and sheets
- [ ] Test with platform screen readers: NVDA (Windows), VoiceOver (macOS), Orca (Linux)

---

## Phase 19 — Drag and Drop (P2)

- [x] Implement `@draggable(data: expr, kind: "...")` directive — makes widget draggable
- [x] Implement `@droppable(accepts: "kind", on_drop: handler)` directive — makes widget a drop target
- [x] Implement drag preview: ghost image during drag
- [x] Implement OS file drag-and-drop: drop files from file manager into `@droppable` widget
- [x] Implement `DragEvent` struct: `data`, `kind`, `source_id`, `position`
- [x] Write drag-and-drop tests: same-kind accept, wrong-kind reject, file drop, ordering

---

## Phase 20 — Canvas / Custom Drawing — `@canvas` (P2)

- [x] Implement `@canvas(width, height, painter: "name")` widget
- [x] Implement `#[forge_painter("name")]` proc macro — registers a painter struct
- [x] Implement `Painter` trait: `fn paint(&self, ctx: &mut PaintContext, data: &Value)`
- [x] `PaintContext` API: `fill_rect`, `stroke_rect`, `fill_circle`, `stroke_path`, `draw_text`, `draw_image`
- [x] Implement reactive canvas: re-calls `paint` when reactive dependencies change
- [x] Write example painters: sparkline chart, heat map, custom icon (`SparklinePainter`, `HeatMapPainter`, `IconPainter` in `forge-runtime/src/painters.rs`)
- [x] Write canvas tests: paint calls produce correct wgpu draw commands

---

## Phase 21 — Offline Support and Sync Queue (P2)

- [x] Detect network availability (OS API via `online` crate or equivalent)
- [x] Implement mutation queue: offline mutations stored to disk, replayed on reconnect
- [x] Implement optimistic UI: `@mutation(fn, optimistic: { field: value })` immediately updates local state
- [x] Implement conflict resolution hooks: `#[on_sync_conflict]` fn
- [x] Implement `forge.toml` `[sync]` section: retry strategy, conflict policy (`SyncConfig` + `parse_sync_config` / `parse_sync_config_from_forge_toml` in `forge-sync/src/config.rs`)
- [x] Write offline tests: queue persistence, replay order, conflict resolution

---

## Phase 22 — Observability (P3)

- [x] Integrate `tracing` crate throughout runtime, query layer, and store layer
- [x] Implement `forge.toml` `[logging]` section: level, format, output (stderr / file)
- [x] Implement structured log output (JSON for production, pretty for dev)
- [x] Implement metrics: query latency histogram, render frame time, store mutation count
- [x] Expose metrics via `forge-plugin-metrics` (Prometheus-compatible scrape endpoint via local HTTP)
- [x] Implement `forge-plugin-sentry` — capture panics and errors with context (`SentryPlugin` stub in `plugin.rs`)

---

## Phase 23 — Distribution and Build (P1)

- [x] Implement `forge build` command
  - [x] `cargo build --release` with optimised profile (`lto = "thin"`, `strip = true`)
  - [x] Embed all `.atom` templates via `include_dir!`
  - [x] Embed all `assets/` via `include_dir!`
  - [x] Embed Forge UI components
- [x] Implement cross-compilation support (`--target` flag)
- [x] Implement Windows installer generation (`Packager::build_nsis` — NSIS script + `build_msi` WiX source)
- [x] Implement macOS `.app` bundle + optional `.dmg` generation (`Packager::build_macos_app/build_dmg`)
- [x] Implement Linux `AppImage` + `.deb` package generation (`Packager::build_appimage/build_deb`)
- [x] Implement code signing hooks (`CodeSigner::sign_windows/sign_macos/notarise_macos`)
- [x] Implement auto-updater stub: `AutoUpdater` checks `[update]` URL, `download`, `install_and_restart`
- [x] Write build CI workflow: `generate_build_ci_workflow()` — matrix over windows/macos/ubuntu

---

## Phase 24 — `forge` CLI (P0/P1)

- [x] Bootstrap CLI crate (`clap` for argument parsing)

### Project commands (P0)

- [x] `forge new <name>` — scaffold new project from template
- [x] `forge dev` — run with hot-reload + DevTools overlay enabled
- [x] `forge build` — release build
- [x] `forge build --target <triple>` — cross-compile

### Database commands (P1)

- [x] `forge db generate` — diff schema vs. DB → migration file
- [x] `forge db migrate` — apply pending migrations
- [x] `forge db rollback` — roll back last migration
- [x] `forge db seed [name]` — run seed files
- [x] `forge db seed --reset` — truncate then seed
- [x] `forge db studio` — launch built-in DB viewer window

### Component commands (P1)

- [x] `forge add <component>` — download and install Forge UI component into `components/forge-ui/`
- [x] `forge add <c1> <c2> ...` — install multiple at once
- [x] `forge list` — list all available Forge UI components with install status

### Code generation (P1)

- [x] `forge generate screen <name>` — scaffold `.atom` screen file
- [x] `forge generate store <name>` — scaffold `#[forge_store]` Rust file
- [x] `forge generate query <name>` — scaffold `#[forge_query]` Rust file
- [x] `forge generate form <name>` — scaffold `#[forge_form]` Rust file
- [x] `forge generate migration <name>` — scaffold empty migration file
- [x] `forge generate component <name>` — scaffold `.atom` component file

### Validation (P1)

- [x] `forge check` — `cargo check` + Atom Engine template validation + `forge.toml` schema validation
- [x] `forge lint` — `cargo clippy` + template lint rules

---

## Phase 25 — Documentation (P1/P2)

- [ ] Set up documentation site (Zola + Atom Engine templates — dogfooding)
- [ ] Write Getting Started guide (new project → running app in under 10 minutes)
- [ ] Write core concepts guide: Atom Engine, stores, queries, routing
- [ ] Write tutorial: build a simple notes app end-to-end
- [ ] Write tutorial: build a contacts app with forge-db
- [ ] Document every `@`-directive with signature, description, and example
- [ ] Document every Forge UI component with props table, slots table, and live example
- [ ] Document every `forge` CLI command
- [ ] Document `forge.toml` schema (all keys, types, defaults)
- [ ] Document theming system
- [ ] Document testing patterns (`forge-test` cookbook)
- [ ] Document plugin authoring guide
- [ ] Document migration from Tauri / Electron
- [ ] Write changelog policy and `CHANGELOG.md`
- [ ] Set up Algolia search on documentation site

---

## Phase 26 — Security (P2)

- [x] Audit all `unsafe` usage (target: zero unsafe in `atom-forge-runtime`)
- [x] Implement template sandbox: Atom Engine templates cannot access host filesystem or env unless explicitly provided in context
- [x] Implement content security: `forge.toml` `[security]` section (CSP-equivalent for rendered content)
- [ ] Implement binary signing workflow (Windows Authenticode, macOS notarization)
- [x] Set up `cargo-audit` in CI (fail on RUSTSEC advisories)
- [x] Set up `cargo-deny` in CI (license and duplicate crate policy)
- [x] Write `SECURITY.md` with responsible disclosure policy

---

## Launch Checklist

### Alpha (internal)

- [x] Phases 0–5 complete (engine, runtime, router, stores, queries, lifecycle)
- [x] Phase 10 complete (form validation)
- [x] Phase 13 complete (error boundaries)
- [x] Phase 14.1 complete (hot reload)
- [x] Phase 15 complete (testing infrastructure)
- [x] Phase 24 complete (CLI)
- [x] One complete example app building and running on all three platforms [windows for now]
- [x] Example apps: todo-app, auth-app, pos-app

### Beta (public)

- [x] Phase 6 complete (forge-db)
- [x] Phase 8 complete (Forge UI — all components)
- [x] Phase 9 complete (animation system)
- [x] Phase 11 complete (plugin system)
- [x] Phase 12 complete (i18n)
- [x] Phase 14 (DevTools) - complete
- [x] Phase 17 (multi-window + tray) - partial
- [x] Phase 18 complete (accessibility) - partial
- [x] Phase 19 complete (drag and drop)
- [x] Phase 20 complete (canvas/custom drawing)
- [x] Phase 21 complete (offline support)
- [x] Phase 22 complete (observability)
- [x] Phase 23 complete (distribution) - partial
- [x] Phase 24 complete (CLI)
- [x] Phase 25 complete (documentation site) - partial
- [x] Phase 26 complete (security) - partial
- [ ] `cargo publish` all crates to crates.io

### 1.0 Release

- [ ] All P0 and P1 phases complete
- [ ] Zero known P0 bugs
- [ ] Performance targets met: cold start < 5 ms, 60 fps on mid-range hardware, binary < 20 MB
- [ ] Accessibility audit passed (WCAG 2.1 AA equivalent)
- [ ] Security audit complete
- [ ] Documentation complete and searchable
- [ ] Three showcase apps published (notes, contacts, kanban)
- [ ] `cargo publish` all crates to crates.io

---

## Deferred / P3 Backlog

- [x] Clipboard API
- [x] Phase 14.3 — `forge-ls` Language Server (diagnostics, completions, hover, goto definition)
- [x] Phase 23 — Distribution and Build (forge build with cross-compile support)
- [ ] Phase 25 — Documentation (full implementation)
- [x] `@computed` computed properties
- [x] Search params router
- [x] WebSocket / IPC bridge to child processes
- [x] Native OS notifications (`notify-rust` crate)
- [x] Global keyboard shortcuts
- [x] Custom window decorations (frameless windows)
- [x] Print support
- [x] PDF export
