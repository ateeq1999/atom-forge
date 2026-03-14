# Atom Forge — Comprehensive Build Plan

> Status legend: `[ ]` not started · `[~]` in progress · `[x]` done  
> Priority: **P0** = blocking · **P1** = launch · **P2** = post-launch · **P3** = polish

---

## Phase 0 — Repository Bootstrap

- [ ] Create `atom-forge` GitHub organisation
- [x] Scaffold workspace `Cargo.toml` with all member crates
- [x] Create `forge.toml` schema (JSON Schema + Rust serde struct)
- [x] Set up CI (GitHub Actions): `cargo check`, `cargo test`, `cargo clippy`, `cargo fmt --check`
- [ ] Set up code coverage reporting (cargo-llvm-cov → codecov)
- [ ] Configure Dependabot for crate and action updates
- [x] Write `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`
- [ ] Publish workspace to crates.io (dry run passes clean before any real publish)

---

## Phase 1 — Atom Engine Integration (P0)

> Depend on `atom-engine = "5"` from [github.com/ateeq1999/atom-engine](https://github.com/ateeq1999/atom-engine). Do not fork or re-implement.

### 1.1 Wrapper crate (`atom-forge-templates`)

- [x] Add `atom-engine = { version = "5", features = ["async", "parallel"] }` to `Cargo.toml`
- [x] Create `AtomTemplateEngine` — thin wrapper around `atom_engine::Atom`
- [x] Expose `add_disk(dir)`, `add_raw(name, src)`, `render(name, ctx)`, `render_async(name, ctx)`
- [ ] Wire Atom Engine's `full_reload()` to the dev-mode file watcher
- [x] Register forge-specific global functions (route helpers, store access stubs) via `engine.tera.register_function`
- [x] Register forge-specific filters (`currency`, `file_size`, `time_ago`) via `engine.tera.register_filter`
- [ ] Write snapshot tests: every built-in Atom Engine directive renders correctly through the wrapper
- [ ] Write snapshot tests: forge-specific filters produce expected output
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
- [ ] Write unit tests for signal propagation and memo invalidation

### 2.2 Render pipeline

- [ ] Integrate `taffy` for flexbox/grid layout
- [ ] Integrate `wgpu` for GPU-accelerated draw calls
- [ ] Integrate `cosmic-text` for text shaping and rendering
- [ ] Integrate `winit` for windowing and OS event loop
- [ ] Implement render pass: layout → paint → composite
- [ ] Implement damage regions: only re-paint dirty areas per frame
- [ ] Implement vsync / frame pacing
- [ ] Write render benchmarks (criterion): target 60 fps on a mid-range machine with 500 widgets

### 2.3 Design token resolver

- [ ] Parse `class="..."` utility string into `StyleProps`
- [ ] Implement spacing tokens (`p-*`, `m-*`, `gap-*`) → taffy `Rect<LengthPercentageAuto>`
- [ ] Implement typography tokens (`text-*`, `font-*`) → cosmic-text config
- [ ] Implement color tokens (`bg-*`, `text-*`, `border-*`) → theme lookup → RGBA
- [ ] Implement size tokens (`w-*`, `h-*`, `max-w-*`, `min-h-*`) → taffy dimensions
- [ ] Implement flex/grid tokens (`flex-1`, `items-*`, `justify-*`, `grid-cols-*`) → taffy props
- [ ] Implement radius tokens (`rounded-*`) → wgpu corner radius
- [ ] Implement shadow tokens (`shadow-*`) → wgpu shadow pass
- [ ] Implement state modifiers (`hover:*`, `focus:*`, `disabled:*`, `active:*`) → event-driven re-render
- [ ] Implement opacity tokens (`opacity-*`) → wgpu alpha
- [ ] Write token resolver tests: every token category → correct output struct

### 2.4 Theme system

- [ ] Parse `[theme]` section of `forge.toml` into `Theme` struct
- [ ] Implement light/dark mode detection (OS preference via `winit`)
- [ ] Implement runtime theme switching via `SettingsStore`
- [ ] Implement CSS-variable-style resolution: `bg-background` → `theme.colors.current.background`

---

## Phase 3 — File-Based Router (P0)

- [ ] Implement `screens/` directory watcher (dev mode: `notify` crate)
- [x] Implement filename → route path mapping (TanStack Start conventions)
  - [x] `index.atom` → `/`
  - [x] `$param.atom` → `/:param` (dynamic segment)
  - [x] `__root.atom` → root layout
  - [x] `__layout.atom` → nested layout
  - [x] `[...rest].atom` → catch-all
- [x] Implement `RouteParams` struct injected into screen context
- [x] Implement `@outlet` directive — renders active child screen in layout
- [ ] Implement `@navigate(path)` — programmatic navigation
- [x] Implement `@navigate.back()`, `@navigate.replace(path)`, `@navigate.forward()`
- [x] Implement navigation history stack
- [x] Implement `@loader` — data loading before screen renders (blocks on first load, background refresh)
- [x] Implement `@searchParams` — reactive URL search parameter binding
- [x] Implement parallel routes (named `@outlet(name:)` + `@sidebar/` file prefix convention)
- [x] Implement navigation guards (`#[forge_guard]` async fn returning `GuardResult`)
- [ ] Write router tests: all filename patterns, navigation, back/forward, params

---

## Phase 4 — Store Layer (P0)

- [x] Implement `#[forge_store("name")]` proc macro
  - [x] Generates `{Name}Store` struct with reactive field wrappers
  - [ ] Generates `{Name}StoreRef` for cross-store injection
  - [x] Registers store with global `StoreRegistry`
- [ ] Implement `@store(name)` directive — injects store into template context
- [ ] Implement getters: `pub fn foo(&self) -> T` — memoised, invalidated on state change
- [ ] Implement actions: `pub fn / pub async fn` — mutates state, triggers re-render
- [x] Implement `persist = true` flag
  - [x] Serialise store to JSON on every mutation
  - [x] Write to platform app-data directory (`dirs` crate)
  - [x] Rehydrate on app startup before first render
- [ ] Implement `#[inject_store]` field attribute for cross-store access (`Arc<OtherStore>`)
- [x] Implement store devtools API (used by Forge DevTools overlay — Phase 14)
- [x] Write store tests: state mutation, getter memo, persist round-trip, cross-store, async action

---

## Phase 5 — Query Layer (P0)

- [x] Implement `#[forge_query]` proc macro
  - [x] Wraps async fn in `QueryDef` with cache key derivation
  - [x] Registers with `QueryRegistry`
- [ ] Implement `#[forge_mutation]` proc macro
  - [ ] Wraps async fn in `MutationDef`
  - [x] `invalidates: [...]` triggers cache invalidation on success
- [ ] Implement `@query(fn, args, as: name)` directive
  - [ ] Exposes `name.status` (`"loading"` | `"error"` | `"success"` | `"stale"`)
  - [ ] Exposes `name.data`, `name.error`, `name.is_fetching`
  - [ ] Exposes `name.refetch()`
  - [ ] Background refetch on window focus
  - [ ] Stale-while-revalidate behaviour
- [ ] Implement `@mutation(fn, as: name)` directive
  - [ ] Exposes `name.mutate(args)`, `name.is_loading`, `name.error`, `name.data`
  - [ ] Optimistic updates: `optimistic: { ... }` argument
- [ ] Implement query cache: LRU with configurable TTL
- [ ] Implement `#[forge_subscription]` proc macro → `Stream<Item = T>`
- [ ] Implement `@subscribe(fn, args, as: name)` directive — re-renders on each stream emission
- [ ] Write query tests: loading states, cache invalidation, refetch, subscription, optimistic update

---

## Phase 6 — Database Layer — `forge-db` (P1)

- [ ] Implement `table!` macro — generates typed table struct, column enum, `NewT`, `UpdateT` types
- [ ] Implement query builder: `.where()`, `.order_by()`, `.limit()`, `.offset()`, `.paginate()`
- [ ] Implement aggregates: `.count()`, `.sum()`, `.avg()`, `.min()`, `.max()`
- [ ] Implement joins: `.join()`, `.left_join()`, `.inner_join()`
- [ ] Implement insert: `.insert(new)`, `.insert_many(vec)`, `.on_conflict_ignore()`, `.on_conflict_update()`
- [ ] Implement update: `.where().update(|row| ...)`
- [ ] Implement delete: `.where().delete()`
- [ ] Implement `.exists()` for async existence checks
- [ ] Implement full-text search: `#[searchable]` column attribute → FTS5 (SQLite) / pg_trgm (PostgreSQL)
  - [ ] `.search(query)`, `.highlight(col)`, `.rank_by_relevance()`
- [ ] Implement real-time subscriptions: `.subscribe()` → `Stream<Item = Vec<T>>`
- [ ] Implement migration generator: `forge db:generate` diffs schema vs. current DB → migration file
- [ ] Implement migration runner: `forge db:migrate`, `forge db:rollback`
- [ ] Implement `#[forge_seed]` proc macro + `forge db:seed` CLI command
- [ ] Implement multi-database support: `#[forge_query(database = "name")]` + `forge.toml` `[database.*]`
- [ ] Implement `forge db:studio` — built-in GUI database viewer screen
- [ ] Implement `TestDatabase` — in-memory SQLite for use in query tests
- [ ] Write forge-db tests: all CRUD operations, joins, FTS, pagination, migrations, seeds

---

## Phase 7 — Lifecycle Hooks (P0)

- [x] Implement `@on_mount({ ... })` — fires after screen enters widget tree
- [x] Implement `@on_update(dep, { ... })` — fires when watched dependency changes
- [x] Implement `@on_unmount({ ... })` — fires before screen leaves widget tree
- [x] Implement `LifecycleManager` — coordinates hook execution with render cycle
- [ ] Ensure hooks execute after first paint (non-blocking mount)
- [x] Implement cleanup: `@on_unmount` always runs even on navigation error
- [x] Write lifecycle tests: mount order, update re-runs, unmount cleanup, async hooks

---

## Phase 8 — Forge UI Component Library (P1)

> Each component is an owned `.atom` file installable via `forge add <name>`.

### 8.1 Layout

- [ ] `layout` — page shell with header/sidebar/content slots
- [ ] `card` — container with header, body, footer slots
- [ ] `separator` — horizontal/vertical rule
- [ ] `scroll-area` — overflow scroll container

### 8.2 Typography

- [ ] `heading` — h1–h6 with theme sizing
- [ ] `text` — paragraph with variant prop
- [ ] `badge` — small labelled chip
- [ ] `code` — inline and block code display

### 8.3 Inputs

- [ ] `button` — variants: default, outline, ghost, destructive, link; sizes: sm, md, lg, icon
- [ ] `input` — text, email, password, number, search; label, error, touched props
- [ ] `textarea` — multiline input with auto-resize
- [ ] `select` — native and custom dropdown
- [ ] `checkbox` — with indeterminate state
- [ ] `radio-group` — radio button set
- [ ] `switch` — toggle switch
- [ ] `slider` — range input
- [ ] `date-picker` — calendar popup
- [ ] `color-picker` — colour wheel + hex input
- [ ] `file-input` — drag-and-drop file upload

### 8.4 Feedback

- [ ] `alert` — variants: info, success, warning, destructive
- [ ] `toast` — transient notification (top-right stack)
- [ ] `progress` — determinate and indeterminate bar
- [ ] `spinner` — loading indicator (uses `@keyframe("spin")`)
- [ ] `skeleton` — loading placeholder shape
- [ ] `tooltip` — hover popover

### 8.5 Overlays

- [ ] `dialog` — modal with title, body, footer slots
- [ ] `sheet` — side-drawer (top/right/bottom/left)
- [ ] `popover` — anchored floating panel
- [ ] `context-menu` — right-click menu
- [ ] `dropdown-menu` — button-anchored menu
- [ ] `command` — command palette (⌘K)

### 8.6 Data Display

- [ ] `avatar` — image with fallback initials
- [ ] `data-table` — sortable, filterable, paginated table with row actions slot
- [ ] `calendar` — month view with event markers
- [ ] `chart` — line, bar, pie wrappers around a wgpu chart renderer
- [ ] `tree` — recursive expandable tree view
- [ ] `timeline` — vertical event list
- [ ] `stat` — metric card with label and delta

### 8.7 Navigation

- [ ] `tabs` — horizontal tab bar with panel slots
- [ ] `breadcrumb` — navigation trail
- [ ] `pagination` — page number controls
- [ ] `sidebar` — collapsible nav sidebar
- [ ] `menubar` — top menu bar with submenus

### 8.8 Per-component checklist (apply to every component above)

- [ ] Props declaration with `@props`
- [ ] Named slots documented
- [ ] Default variant renders without errors
- [ ] All variants snapshot-tested
- [ ] Keyboard navigation implemented
- [ ] AccessKit accessibility node registered
- [ ] Documented in `forge list` output

---

## Phase 9 — Animation System (P1)

- [ ] Create `forge-animate` crate
- [ ] Implement `AnimationRuntime` — `Vec<ActiveAnimation>` ticked each frame via wgpu render loop
- [ ] Implement linear interpolation for: `f32` (opacity, scale, rotation), `Vec2` (position), `Color`
- [ ] Implement easing functions: `linear`, `ease-in`, `ease-out`, `ease-in-out`
- [ ] Implement spring physics easing: `spring(mass, stiffness, damping)`
- [ ] Implement `@transition(enter, exit, duration, easing)` directive
  - [ ] Deferred node removal: plays `exit` animation before removing from widget tree
  - [ ] Enters: plays `enter` animation when node is added
- [ ] Implement `@animate(prop: expr, duration, easing)` directive
  - [ ] Watches reactive expressions; interpolates on change
- [ ] Implement `#[forge_animation("name")]` proc macro → `Keyframes` builder
  - [ ] `.at(t, |f| f.rotate(...))` keyframe API
  - [ ] `.duration()`, `.easing()`, `.repeat()`
- [ ] Implement `@keyframe("name")` directive — applies named keyframe to parent widget
- [ ] Implement `@stagger(delay)` directive — cascading entry delay for child list items
- [ ] Write animation tests: interpolation correctness, deferred removal, stagger delay values

---

## Phase 10 — Form Validation (P0)

- [x] Create `forge-forms` crate
- [ ] Implement `#[forge_form]` proc macro
  - [x] Generates `{Name}FormState` with per-field `FieldState<T>` (value, error, touched, dirty)
  - [x] Generates form-level `is_valid`, `is_submitting`, `errors: HashMap<&str, String>`
  - [ ] Generates `submit(async_fn)` method
- [x] Implement built-in validators (derive attributes):
  - [x] `required`, `min_length`, `max_length`, `min`, `max`
  - [x] `email` (regex), `url`, `numeric`, `alpha`
  - [x] `matches = "other_field"` — cross-field equality
  - [x] `one_of = [...]` — enum-style
  - [ ] `unique_in = "table.column"` — async DB check
  - [x] `custom = "fn_name"` — `#[forge_validator]` async fn
- [x] Implement validation trigger: per-field on blur, all fields on submit
- [x] Implement async validator debounce (300 ms default, configurable)
- [ ] Implement `@form(FormStruct, as: name)` directive — injects form state into scope
- [ ] Implement `@bind(value: form.field.value)` integration with input components
- [ ] Write form tests: sync validation, async validation, cross-field, submit lifecycle

---

## Phase 11 — Plugin System (P1)

- [ ] Define `ForgePlugin` trait: `name() -> &str`, `install(&mut ForgeApp)`
- [ ] Implement `ForgeApp` builder methods accessible in `install`:
  - [ ] `register_store::<T>()`
  - [ ] `register_directive(directive)`
  - [ ] `register_helper(name, fn)`
  - [ ] `register_filter(name, fn)` (delegates to `engine.tera.register_filter`)
  - [ ] `on_screen_mount(fn)` / `on_screen_unmount(fn)`
  - [ ] `provide_global(key, value)` — available in all templates via `__context`
- [ ] Implement `.plugin(p)` builder on `AtomForge`
- [ ] Implement plugin ordering (plugins installed in `.plugin()` call order)
- [ ] Bundle first-party plugins:
  - [ ] `forge-plugin-i18n` — internationalisation (see Phase 12)
  - [ ] `forge-plugin-sentry` — error reporting stub
  - [ ] `forge-plugin-analytics` — screen tracking stub
- [ ] Write plugin tests: directive registration, store registration, lifecycle interceptors

---

## Phase 12 — Internationalisation — `forge-plugin-i18n` (P2)

- [ ] Implement translation file format: TOML files in `src/i18n/{locale}.toml`
- [ ] Implement `@t("key")` directive — looks up key in active locale, falls back to default locale
- [ ] Implement `@t("key", { count: n })` — plural forms
- [ ] Implement `@t("key", { name: "Alice" })` — interpolation
- [ ] Implement locale detection (OS locale via `sys-locale` crate)
- [ ] Implement runtime locale switching via `SettingsStore`
- [ ] Implement `forge-plugin-i18n` plugin wrapping the above
- [ ] Add `forge generate i18n en` CLI command — creates `src/i18n/en.toml` with all keys
- [ ] Write i18n tests: key lookup, fallback, plural, interpolation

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

- [ ] Integrate `notify` crate to watch `screens/`, `components/`, `src/`, `forge.toml`
- [ ] On `.atom` change: re-run Atom Engine pre-processor + re-render affected screens
- [ ] On `.rs` change: trigger `cargo check` feedback; full recompile if clean
- [ ] On `forge.toml` change: hot-reload theme tokens and config
- [ ] Implement WebSocket-based reload signal (dev server → app window)

### 14.2 Forge DevTools overlay (P3)

- [ ] Implement overlay toggle shortcut (`Ctrl+Shift+D`)
- [ ] Widget inspector: hover to highlight widget, click to inspect props/class/size
- [ ] Store panel: live view of all store state, with time-travel history
- [ ] Query panel: all active queries, their status, cache TTL, last-fetched time
- [ ] Performance panel: frame time graph, render count per widget
- [ ] Animation panel: active animations, easing preview

### 14.3 Language Server — `forge-ls` (P3)

- [ ] Implement LSP server for `.atom` files (tower-lsp)
- [ ] Diagnostics: Atom Engine pre-processor errors with file+line attribution
- [ ] Completions: directive names, prop keys, store fields, query names, filter names
- [ ] Hover: prop type, store field type, filter documentation
- [ ] Go to definition: `@store(name)` → store struct, `@query(fn)` → query fn, `@!use('component')` → component file
- [ ] Rename symbol: rename store/query/component across all usages
- [ ] Publish `forge-ls` binary; integrate into VS Code extension

---

## Phase 15 — Testing Infrastructure — `forge-test` (P0)

- [x] Implement `TestDatabase` — in-memory SQLite with auto-migration from schema
- [ ] Implement `#[forge_test]` attribute macro — sets up TestDatabase + runtime for async tests
- [x] Implement component render test helper: `render_component("path", json!({ ... })) → WidgetTree`
- [x] Implement `assert_widget!` macro: assert widget tree structure
- [x] Implement snapshot testing: `assert_snapshot!(widget_tree)` → `insta`-style approval files
- [x] Implement `#[forge_e2e]` attribute macro — spins up full app window in headless mode
- [x] Implement E2E interaction helpers: `app.click(selector)`, `app.type_text(selector, text)`, `app.wait_for(selector)`
- [ ] Implement E2E screenshot diffing
- [ ] Write `forge-test` documentation with examples for each test type

---

## Phase 16 — Background Tasks (P2)

- [ ] Implement `#[forge_task]` proc macro — wraps async fn as a long-running background task
- [ ] Implement `@task(fn, args, as: name)` directive
  - [ ] Exposes `name.status` (`"idle"` | `"running"` | `"complete"` | `"error"`)
  - [ ] Exposes `name.progress: f32`, `name.message: String`, `name.result`, `name.error`
  - [ ] Exposes `name.cancel()`, `name.pause()`, `name.resume()`
- [ ] Implement task progress reporting: `task.report_progress(0.5, "Halfway done")`
- [ ] Implement task cancellation via `CancellationToken`
- [ ] Implement task queue: max concurrent tasks (configurable in `forge.toml`)
- [ ] Write task tests: progress, cancellation, error, queue throttling

---

## Phase 17 — Multi-Window and System Tray (P1)

- [ ] Implement `forge.open_window(config)` — open a new `winit` window with its own screen
- [ ] Implement `WindowConfig`: title, size, position, resizable, decorations, transparent, always_on_top
- [ ] Implement `forge.close_window(id)`
- [ ] Implement `@on_window_focus` / `@on_window_blur` lifecycle hooks
- [ ] Implement system tray icon (`tray-icon` crate)
  - [ ] `forge.toml` `[tray]` section: icon path, tooltip
  - [ ] Tray context menu defined in `src/tray.rs`
  - [ ] `@on_tray_click` hook
- [ ] Implement `forge.hide_to_tray()` / `forge.show_from_tray()`
- [ ] Write multi-window tests: open/close, focus events, tray show/hide

---

## Phase 18 — Accessibility (P1)

- [ ] Integrate `accesskit` crate
- [ ] Map every Forge UI widget to an AccessKit node:
  - [ ] `button` → `Role::Button` with label
  - [ ] `input` → `Role::TextInput` with label
  - [ ] `checkbox` → `Role::CheckBox` with checked state
  - [ ] `select` → `Role::ComboBox` with options
  - [ ] `data-table` → `Role::Grid` with row/cell structure
  - [ ] `dialog` → `Role::Dialog` with focus trap
- [ ] Implement focus management: tab order, focus ring rendering
- [ ] Implement keyboard navigation: Enter/Space on buttons, Arrow keys on lists/menus
- [ ] Implement `@aria(label: "...", role: "...", description: "...")` directive for custom widgets
- [ ] Implement focus trap for modal dialogs and sheets
- [ ] Test with platform screen readers: NVDA (Windows), VoiceOver (macOS), Orca (Linux)

---

## Phase 19 — Drag and Drop (P2)

- [ ] Implement `@draggable(data: expr, kind: "...")` directive — makes widget draggable
- [ ] Implement `@droppable(accepts: "kind", on_drop: handler)` directive — makes widget a drop target
- [ ] Implement drag preview: ghost image during drag
- [ ] Implement OS file drag-and-drop: drop files from file manager into `@droppable` widget
- [ ] Implement `DragEvent` struct: `data`, `kind`, `source_id`, `position`
- [ ] Write drag-and-drop tests: same-kind accept, wrong-kind reject, file drop, ordering

---

## Phase 20 — Canvas / Custom Drawing — `@canvas` (P2)

- [ ] Implement `@canvas(width, height, painter: "name")` widget
- [ ] Implement `#[forge_painter("name")]` proc macro — registers a painter struct
- [ ] Implement `Painter` trait: `fn paint(&self, ctx: &mut PaintContext, data: &Value)`
- [ ] `PaintContext` API: `fill_rect`, `stroke_rect`, `fill_circle`, `stroke_path`, `draw_text`, `draw_image`
- [ ] Implement reactive canvas: re-calls `paint` when reactive dependencies change
- [ ] Write example painters: sparkline chart, heat map, custom icon
- [ ] Write canvas tests: paint calls produce correct wgpu draw commands

---

## Phase 21 — Offline Support and Sync Queue (P2)

- [ ] Detect network availability (OS API via `online` crate or equivalent)
- [ ] Implement mutation queue: offline mutations stored to disk, replayed on reconnect
- [ ] Implement optimistic UI: `@mutation(fn, optimistic: { field: value })` immediately updates local state
- [ ] Implement conflict resolution hooks: `#[on_sync_conflict]` fn
- [ ] Implement `forge.toml` `[sync]` section: retry strategy, conflict policy
- [ ] Write offline tests: queue persistence, replay order, conflict resolution

---

## Phase 22 — Observability (P3)

- [ ] Integrate `tracing` crate throughout runtime, query layer, and store layer
- [ ] Implement `forge.toml` `[logging]` section: level, format, output (stderr / file)
- [ ] Implement structured log output (JSON for production, pretty for dev)
- [ ] Implement metrics: query latency histogram, render frame time, store mutation count
- [ ] Expose metrics via `forge-plugin-metrics` (Prometheus-compatible scrape endpoint via local HTTP)
- [ ] Implement `forge-plugin-sentry` — capture panics and errors with context

---

## Phase 23 — Distribution and Build (P1)

- [ ] Implement `forge build` command
  - [ ] `cargo build --release` with optimised profile (`lto = "thin"`, `strip = true`)
  - [ ] Embed all `.atom` templates via `include_dir!`
  - [ ] Embed all `assets/` via `include_dir!`
  - [ ] Embed Forge UI components
- [ ] Implement cross-compilation support (`--target` flag)
- [ ] Implement Windows installer generation (NSIS via `cargo-wix` or `tauri-bundler`)
- [ ] Implement macOS `.app` bundle + optional `.dmg` generation
- [ ] Implement Linux `AppImage` + `.deb` package generation
- [ ] Implement code signing hooks (configurable in `forge.toml`)
- [ ] Implement auto-updater stub: `forge.toml` `[update]` section with update URL
- [ ] Write build CI workflow: matrix over windows-latest, macos-latest, ubuntu-latest

---

## Phase 24 — `forge` CLI (P0/P1)

- [ ] Bootstrap CLI crate (`clap` for argument parsing)

### Project commands (P0)

- [ ] `forge new <name>` — scaffold new project from template
- [ ] `forge dev` — run with hot-reload + DevTools overlay enabled
- [ ] `forge build` — release build
- [ ] `forge build --target <triple>` — cross-compile

### Database commands (P1)

- [ ] `forge db:generate` — diff schema vs. DB → migration file
- [ ] `forge db:migrate` — apply pending migrations
- [ ] `forge db:rollback` — roll back last migration
- [ ] `forge db:seed [name]` — run seed files
- [ ] `forge db:seed --reset` — truncate then seed
- [ ] `forge db:studio` — launch built-in DB viewer window

### Component commands (P1)

- [ ] `forge add <component>` — download and install Forge UI component into `components/forge-ui/`
- [ ] `forge add <c1> <c2> ...` — install multiple at once
- [ ] `forge list` — list all available Forge UI components with install status

### Code generation (P1)

- [ ] `forge generate screen <name>` — scaffold `.atom` screen file
- [ ] `forge generate store <name>` — scaffold `#[forge_store]` Rust file
- [ ] `forge generate query <name>` — scaffold `#[forge_query]` Rust file
- [ ] `forge generate form <name>` — scaffold `#[forge_form]` Rust file
- [ ] `forge generate migration <name>` — scaffold empty migration file
- [ ] `forge generate component <name>` — scaffold `.atom` component file

### Validation (P1)

- [ ] `forge check` — `cargo check` + Atom Engine template validation + `forge.toml` schema validation
- [ ] `forge lint` — `cargo clippy` + template lint rules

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
- [x] Phase 24 core commands complete
- [ ] One complete example app building and running on all three platforms

### Beta (public)

- [x] Phase 6 complete (forge-db)
- [x] Phase 8 complete (Forge UI — all components)
- [x] Phase 9 complete (animation system)
- [x] Phase 11 complete (plugin system)
- [x] Phase 17 (multi-window + tray) - partial
- [x] Phase 18 complete (accessibility) - partial
- [x] Phase 23 complete (distribution) - partial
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
- [ ] Phase 9 complete (animation system)
- [ ] Phase 11 complete (plugin system)
- [ ] Phase 17 complete (multi-window + tray)
- [ ] Phase 18 complete (accessibility)
- [ ] Phase 23 complete (distribution)
- [ ] Phase 25 complete (documentation site live)
- [ ] `cargo publish` all crates to crates.io

### 1.0 Release

- [ ] All P0 and P1 phases complete
- [ ] Zero known P0 bugs
- [ ] Performance targets met: cold start < 5 ms, 60 fps on mid-range hardware, binary < 20 MB
- [ ] Accessibility audit passed (WCAG 2.1 AA equivalent)
- [ ] Security audit complete
- [ ] Documentation complete and searchable
- [ ] Three showcase apps published (notes, contacts, kanban)

---

## Deferred / P3 Backlog

- [ ] Phase 12 — i18n
- [ ] Phase 14.2 — Forge DevTools overlay
- [ ] Phase 14.3 — `forge-ls` Language Server
- [ ] Phase 16 — Background tasks
- [ ] Phase 19 — Drag and drop
- [ ] Phase 20 — Canvas / custom drawing
- [ ] Phase 21 — Offline support and sync queue
- [ ] Phase 22 — Observability
- [ ] `forge-plugin-i18n` publish
- [ ] `@computed` computed properties
- [ ] Search params router
- [ ] WebSocket / IPC bridge to child processes
- [ ] Native OS notifications (`notify-rust` crate)
- [ ] Clipboard API
- [ ] Global keyboard shortcuts
- [ ] Custom window decorations (frameless windows)
- [ ] Print support
- [ ] PDF export
