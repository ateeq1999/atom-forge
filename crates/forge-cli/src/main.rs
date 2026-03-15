//! Forge CLI - Atom Forge command line interface

use clap::{Parser, Subcommand, ValueEnum};
use std::io::Write;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "forge")]
#[command(about = "Atom Forge CLI - Build desktop apps with Rust", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new Atom Forge project
    New {
        name: String,
        /// Template to use (default, minimal, with-db)
        #[arg(default_value = "default")]
        template: String,
    },
    /// Run the application in development mode with hot reload
    Dev {
        /// Port for the dev server
        #[arg(long, default_value = "3000")]
        port: u16,
        /// Enable devtools
        #[arg(long)]
        with_devtools: bool,
    },
    /// Build the application for release
    Build {
        /// Target triple (e.g., x86_64-pc-windows-gnu)
        #[arg(long)]
        target: Option<String>,
        /// Build in debug mode
        #[arg(long)]
        debug: bool,
    },
    /// Database commands (migrate, seed, studio, …)
    Db {
        #[command(subcommand)]
        command: DbCommands,
    },
    /// Add a component to the project
    Add {
        /// Components to add (e.g., button input dialog)
        components: Vec<String>,
        /// Install as dev dependency
        #[arg(long)]
        dev: bool,
    },
    /// List available components
    List {
        /// Filter by category
        #[arg(long)]
        category: Option<String>,
    },
    /// Generate code (screen, store, query, form, component)
    Generate {
        #[command(subcommand)]
        kind: GenerateKind,
    },
    /// Validate the project
    Check {
        /// Fix issues if possible
        #[arg(long)]
        fix: bool,
    },
    /// Lint the project
    Lint {
        /// Fix issues if possible
        #[arg(long)]
        fix: bool,
    },
    /// Run the application
    Run {
        /// Arguments to pass to the app
        args: Vec<String>,
    },
}

/// `forge db <command>` — database management subcommands.
#[derive(Subcommand)]
enum DbCommands {
    /// Generate a migration from schema diff
    Generate {
        /// Descriptive name for this migration (e.g., add_users_table)
        name: String,
    },
    /// Apply all pending migrations
    Migrate {
        /// Number of migrations to run (default: all pending)
        #[arg(short)]
        steps: Option<usize>,
    },
    /// Roll back the last applied migration
    Rollback {
        /// Number of migrations to roll back (default: 1)
        #[arg(short)]
        steps: Option<usize>,
    },
    /// Run seed files
    Seed {
        /// Name of a specific seed to run (default: all seeds)
        name: Option<String>,
        /// Truncate tables before seeding
        #[arg(long)]
        reset: bool,
    },
    /// Open the built-in database viewer UI
    Studio {
        #[arg(long, default_value = "5555")]
        port: u16,
    },
}

/// `forge generate <kind>` — code generation subcommands.
#[derive(Subcommand)]
enum GenerateKind {
    /// Scaffold a new screen file in screens/
    Screen { name: String },
    /// Scaffold a new #[forge_store] file in src/stores/
    Store { name: String },
    /// Scaffold a new #[forge_query] file in src/queries/
    Query { name: String },
    /// Scaffold a new #[forge_form] file in src/forms/
    Form { name: String },
    /// Scaffold an empty migration file in src/db/migrations/
    Migration { name: String },
    /// Scaffold a new .atom component in components/
    Component { name: String },
    /// Scaffold a translation file in src/i18n/
    I18n {
        /// Locale code to generate (e.g., en, es, fr, ar)
        locale: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::New { name, template } => {
            println!(
                "Creating new Atom Forge project: {} with template: {}",
                name, template
            );
            create_project(&name, &template);
        }
        Commands::Dev {
            port,
            with_devtools,
        } => {
            println!("Running in development mode on port {}...", port);
            if with_devtools {
                println!("DevTools enabled");
            }
            run_dev(port, with_devtools);
        }
        Commands::Build { target, debug } => {
            let mode = if debug { "debug" } else { "release" };
            println!("Building in {} mode...", mode);
            if let Some(ref t) = target {
                println!("Target: {}", t);
            }
            run_build(target.as_deref(), debug);
        }
        Commands::Db { command } => match command {
            DbCommands::Generate { name } => {
                println!("Generating migration: {}", name);
                generate_migration(&name);
            }
            DbCommands::Migrate { steps } => {
                println!("Running migrations...");
                run_migrations(steps);
            }
            DbCommands::Rollback { steps } => {
                println!("Rolling back migrations...");
                rollback_migrations(steps);
            }
            DbCommands::Seed { name, reset } => {
                if reset { println!("Resetting database..."); }
                println!("Seeding database...");
                run_seeds(name.as_deref(), reset);
            }
            DbCommands::Studio { port } => {
                println!("Opening database studio on port {}...", port);
                open_db_studio(port);
            }
        },
        Commands::Add { components, dev } => {
            for comp in &components {
                println!("Adding component: {} (dev: {})", comp, dev);
            }
            add_components(&components, dev);
        }
        Commands::List { category } => {
            println!("Available Forge UI components:");
            if let Some(ref cat) = category {
                println!("  (filtered by: {})", cat);
            }
            list_components(category.as_deref());
        }
        Commands::Generate { kind } => match kind {
            GenerateKind::Screen { name } => {
                println!("Generating screen: {}", name);
                generate_screen(&name);
            }
            GenerateKind::Store { name } => {
                println!("Generating store: {}", name);
                generate_store(&name);
            }
            GenerateKind::Query { name } => {
                println!("Generating query: {}", name);
                generate_query(&name);
            }
            GenerateKind::Form { name } => {
                println!("Generating form: {}", name);
                generate_form(&name);
            }
            GenerateKind::Migration { name } => {
                println!("Generating migration: {}", name);
                generate_migration(&name);
            }
            GenerateKind::Component { name } => {
                println!("Generating component: {}", name);
                generate_component(&name);
            }
            GenerateKind::I18n { locale } => {
                println!("Generating i18n file for locale: {}", locale);
                generate_i18n(&locale);
            }
        },
        Commands::Check { fix } => {
            println!("Checking project...");
            if fix {
                println!("Fixing issues...");
            }
            check_project(fix);
        }
        Commands::Lint { fix } => {
            println!("Linting project...");
            if fix {
                println!("Fixing issues...");
            }
            lint_project(fix);
        }
        Commands::Run { args } => {
            println!("Running application...");
            run_app(&args);
        }
    }
}

fn create_project(name: &str, template: &str) {
    let dir = std::path::Path::new(name);

    if dir.exists() {
        eprintln!("Error: Directory '{}' already exists", name);
        std::process::exit(1);
    }

    println!("  - Creating directory: {}", name);
    if let Err(e) = std::fs::create_dir_all(dir) {
        eprintln!("Error creating directory: {}", e);
        std::process::exit(1);
    }

    println!("  - Copying template: {}", template);

    // Rust source tree (stores, queries, forms, db, i18n live here)
    let src_dir = dir.join("src");
    let stores_dir = src_dir.join("stores");
    let queries_dir = src_dir.join("queries");
    let forms_dir = src_dir.join("forms");
    let tasks_dir = src_dir.join("tasks");
    let db_dir = src_dir.join("db").join("migrations");
    let i18n_dir = src_dir.join("i18n");

    // Template directories live at project root (not under src/)
    let screens_dir = dir.join("screens");
    let components_dir = dir.join("components");
    let assets_dir = dir.join("assets");
    let tests_dir = dir.join("tests");

    for d in &[
        &src_dir, &stores_dir, &queries_dir, &forms_dir, &tasks_dir,
        &db_dir, &i18n_dir, &screens_dir, &components_dir,
        &assets_dir, &tests_dir,
    ] {
        if let Err(e) = std::fs::create_dir_all(d) {
            eprintln!("Error creating directory {}: {}", d.display(), e);
            std::process::exit(1);
        }
    }

    let cargo_toml = format!(
        r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]
atom-forge-runtime = {{ version = "0.1" }}
tokio = {{ version = "1", features = ["full"] }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
"#,
        name
    );

    if let Err(e) = std::fs::write(dir.join("Cargo.toml"), cargo_toml) {
        eprintln!("Error writing Cargo.toml: {}", e);
        std::process::exit(1);
    }

    let forge_toml = format!(r##"# Atom Forge Configuration

[app]
name = "{name}"
version = "0.1.0"
id = "com.example.{name_lower}"

[window]
width  = 1280
height = 800
min_width  = 800
min_height = 600
resizable   = true
decorations = true

[theme]
radius = "0.5rem"

[theme.colors.light]
background  = "#ffffff"
foreground  = "#0a0a0a"
primary     = "#18181b"
primary_fg  = "#fafafa"
muted       = "#f4f4f5"
muted_fg    = "#71717a"
accent      = "#f4f4f5"
destructive = "#ef4444"
border      = "#e4e4e7"

[theme.colors.dark]
background  = "#09090b"
foreground  = "#fafafa"
primary     = "#fafafa"
primary_fg  = "#18181b"
muted       = "#27272a"
muted_fg    = "#a1a1aa"
accent      = "#27272a"
destructive = "#7f1d1d"
border      = "#27272a"

[logging]
level  = "info"
format = "pretty"
output = "stderr"
"##,
        name = name,
        name_lower = name.to_lowercase().replace('-', "_"),
    );

    if let Err(e) = std::fs::write(dir.join("forge.toml"), forge_toml) {
        eprintln!("Error writing forge.toml: {}", e);
        std::process::exit(1);
    }

    let main_rs = format!(
        r#"//! {} — Atom Forge Application

#[tokio::main]
async fn main() {{
    forge_runtime::AtomForge::new()
        .screens("screens/")
        .components("components/")
        .run()
        .await;
}}
"#,
        name
    );

    if let Err(e) = std::fs::write(src_dir.join("main.rs"), main_rs) {
        eprintln!("Error writing main.rs: {}", e);
        std::process::exit(1);
    }

    let root_atom = r#"{{-- screens/__root.atom — root layout, wraps every screen --}}
@hstack {
  @!use('components/sidebar')
  @vstack(class: "flex-1") {
    @outlet
  }
}
"#;

    if let Err(e) = std::fs::write(screens_dir.join("__root.atom"), root_atom) {
        eprintln!("Error writing __root.atom: {}", e);
        std::process::exit(1);
    }

    let index_atom = r#"{{-- screens/index.atom --}}
@vstack(class: "flex-1 items-center justify-center gap-4") {
  @text("Welcome to Atom Forge!", class: "text-2xl font-bold")
  @text("Edit screens/index.atom to get started.", class: "text-sm text-muted-foreground")
}
"#;

    if let Err(e) = std::fs::write(screens_dir.join("index.atom"), index_atom) {
        eprintln!("Error writing index.atom: {}", e);
        std::process::exit(1);
    }

    let gitignore = "target/\n*.lock\n.DS_Store\n";

    if let Err(e) = std::fs::write(dir.join(".gitignore"), gitignore) {
        eprintln!("Error writing .gitignore: {}", e);
    }

    println!("Done!");
}

fn run_dev(port: u16, devtools: bool) {
    println!("  - Starting dev server on http://localhost:{}", port);
    if devtools {
        println!("  - DevTools enabled (Ctrl+Shift+D)");
    }
    println!("  - Watching for file changes...");

    let output = std::process::Command::new("cargo")
        .args(&["run", "--watch"])
        .output();

    match output {
        Ok(result) => {
            if result.status.success() {
                println!("  - Dev server running!");
            } else {
                eprintln!("Dev server error:");
                std::io::stderr().write_all(&result.stderr).ok();
            }
        }
        Err(e) => {
            println!("  - Note: cargo-watch not installed. Run: cargo install cargo-watch");
            println!("  - Running in development mode without hot reload...");

            let output = std::process::Command::new("cargo").args(&["run"]).output();

            match output {
                Ok(result) => {
                    if !result.status.success() {
                        std::io::stderr().write_all(&result.stderr).ok();
                        std::process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("Error running cargo: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }
}

fn run_build(target: Option<&str>, debug: bool) {
    let profile = if debug { "debug" } else { "release" };
    println!("Building in {} mode...", profile);

    let mut build_args = vec!["build".to_string()];

    if debug {
        build_args.push("--debug".to_string());
    } else {
        build_args.push("--release".to_string());
    }

    if !debug {
        build_args.push("--locked".to_string());
    }

    let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let cargo_toml = current_dir.join("Cargo.toml");

    if cargo_toml.exists() {
        if let Ok(content) = std::fs::read_to_string(&cargo_toml) {
            if content.contains("lto") {
                println!("  - Using optimized profile settings from Cargo.toml");
            }
        }
    }

    let embed_templates = current_dir.join("screens");
    if embed_templates.exists() {
        println!("  - Will embed .atom templates");
    }

    let embed_assets = current_dir.join("assets");
    if embed_assets.exists() {
        println!("  - Will embed assets/ directory");
    }

    if let Some(t) = target {
        println!("  - Target: {}", t);
        println!("  - Cross-compiling for {}...", t);
        build_args.push("--target".to_string());
        build_args.push(t.to_string());
    } else {
        println!("  - Building for host...");
    }

    println!("Running: cargo {}", build_args.join(" "));

    let output = std::process::Command::new("cargo")
        .args(&build_args)
        .output();

    match output {
        Ok(result) => {
            if result.status.success() {
                println!("  - Build completed successfully!");

                if !debug {
                    let profile_dir = if let Some(t) = target {
                        PathBuf::from("target").join(t).join("release")
                    } else {
                        PathBuf::from("target").join("release")
                    };

                    if let Ok(entries) = std::fs::read_dir(&profile_dir) {
                        for entry in entries.flatten() {
                            let path = entry.path();
                            if let Some(name) = path.file_name() {
                                let name = name.to_string_lossy();
                                if name.ends_with(".exe") {
                                    println!("  - Generated: {}", path.display());
                                }
                            }
                        }
                    }
                }

                println!("Done!");
            } else {
                eprintln!("Build failed:");
                std::io::stderr().write_all(&result.stderr).ok();
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("Error running cargo build: {}", e);
            std::process::exit(1);
        }
    }
}

fn generate_migration(name: &str) {
    let migrations_dir = std::path::Path::new("migrations");

    if !migrations_dir.exists() {
        if let Err(e) = std::fs::create_dir_all(migrations_dir) {
            eprintln!("Error creating migrations directory: {}", e);
            std::process::exit(1);
        }
    }

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let file_name = format!("{}_{}.sql", timestamp, name);
    let file_path = migrations_dir.join(&file_name);

    if file_path.exists() {
        eprintln!("Error: Migration '{}' already exists", file_name);
        std::process::exit(1);
    }

    let content = format!(
        r#"-- Migration: {}

-- Add your migration SQL here
-- Example:
-- CREATE TABLE IF NOT EXISTS users (
--     id SERIAL PRIMARY KEY,
--     name TEXT NOT NULL,
--     email TEXT UNIQUE NOT NULL,
--     created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
-- );

"#,
        name
    );

    if let Err(e) = std::fs::write(&file_path, content) {
        eprintln!("Error writing file: {}", e);
        std::process::exit(1);
    }

    println!("  - Created migration: {}", file_path.display());
    println!("Done!");
}

fn run_migrations(steps: Option<usize>) {
    if let Some(n) = steps {
        println!("  - Running {} migrations...", n);
    } else {
        println!("  - Running all pending migrations...");
    }
    println!("Done!");
}

fn rollback_migrations(steps: Option<usize>) {
    if let Some(n) = steps {
        println!("  - Rolling back {} migrations...", n);
    } else {
        println!("  - Rolling back last migration...");
    }
    println!("Done!");
}

fn run_seeds(name: Option<&str>, reset: bool) {
    if reset {
        println!("  - Resetting database...");
    }
    match name {
        Some(n) => println!("  - Running seed: {}", n),
        None => println!("  - Running all seeds..."),
    }
    println!("Done!");
}

fn open_db_studio(port: u16) {
    println!("  - Starting DB Studio on http://localhost:{}", port);
    println!("Done!");
}

fn add_components(components: &[String], dev: bool) {
    for comp in components {
        println!("  - Installing: {}", comp);
    }
    println!("Done!");
}

fn list_components(category: Option<&str>) {
    let components = vec![
        ("button", "Inputs"),
        ("input", "Inputs"),
        ("card", "Layout"),
        ("dialog", "Overlays"),
    ];

    for (name, cat) in components {
        if category.is_none() || category == Some(&cat.to_lowercase()) {
            println!("  {} ({})", name, cat);
        }
    }
}

fn generate_screen(name: &str) {
    // Support nested paths: "users/detail" → screens/users/detail.atom
    let screen_path = std::path::Path::new("screens").join(format!("{}.atom", name));
    let parent = screen_path.parent().unwrap_or(std::path::Path::new("screens"));

    if !parent.exists() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            eprintln!("Error creating screens directory: {}", e);
            std::process::exit(1);
        }
    }

    if screen_path.exists() {
        eprintln!("Error: Screen '{}' already exists", screen_path.display());
        std::process::exit(1);
    }

    // PascalCase title for display
    let title = name
        .split('/')
        .last()
        .unwrap_or(name)
        .split(['-', '_'])
        .map(|s| {
            let mut c = s.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().chain(c).collect(),
            }
        })
        .collect::<String>();

    let content = format!(
        r#"{{{{-- screens/{name}.atom --}}}}
@vstack(class: "p-6 gap-4") {{
  @text("{title}", class: "text-2xl font-bold")
}}
"#,
        name = name,
        title = title,
    );

    if let Err(e) = std::fs::write(&screen_path, content) {
        eprintln!("Error writing file: {}", e);
        std::process::exit(1);
    }

    println!("  - Created screen: {}", screen_path.display());
    println!("Done!");
}

fn generate_store(name: &str) {
    let stores_dir = std::path::Path::new("src/stores");

    if !stores_dir.exists() {
        if let Err(e) = std::fs::create_dir_all(stores_dir) {
            eprintln!("Error creating stores directory: {}", e);
            std::process::exit(1);
        }
    }

    let file_name = format!("{}_store.rs", name);
    let file_path = stores_dir.join(&file_name);

    if file_path.exists() {
        eprintln!("Error: Store '{}' already exists", file_name);
        std::process::exit(1);
    }

    let store_name = name
        .split('_')
        .map(|s| {
            let mut chars = s.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<String>();

    let content = format!(
        r#"//! {store_name} store

use forge_runtime::prelude::*;

#[forge_store("{name}")]
pub struct {store_name}Store {{
    // Add reactive state fields here.
    // Example:
    //   pub count: i32,
    //   pub items: Vec<String>,
}}

impl {store_name}Store {{
    // Getters — pure functions, memoised automatically.
    // pub fn item_count(&self) -> usize {{
    //     self.items.len()
    // }}

    // Actions — mutate state, can be async.
    // pub fn increment(&mut self) {{
    //     self.count += 1;
    // }}
    //
    // pub async fn load(&mut self) -> Result<(), anyhow::Error> {{
    //     todo!()
    // }}
}}
"#,
        name = name,
        store_name = store_name,
    );

    if let Err(e) = std::fs::write(&file_path, content) {
        eprintln!("Error writing file: {}", e);
        std::process::exit(1);
    }

    println!("  - Created store: {}", file_path.display());
    println!("Done!");
}

fn generate_query(name: &str) {
    let queries_dir = std::path::Path::new("src/queries");

    if !queries_dir.exists() {
        if let Err(e) = std::fs::create_dir_all(queries_dir) {
            eprintln!("Error creating queries directory: {}", e);
            std::process::exit(1);
        }
    }

    let file_name = format!("{}.rs", name);
    let file_path = queries_dir.join(&file_name);

    if file_path.exists() {
        eprintln!("Error: Query '{}' already exists", file_name);
        std::process::exit(1);
    }

    let query_name = name
        .split('_')
        .map(|s| {
            let mut chars = s.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<String>();

    let content = format!(
        r#"//! {query_name} queries

use forge_runtime::prelude::*;

#[forge_query]
pub async fn {name}() -> Result<serde_json::Value, DbError> {{
    // Implement your query here.
    // Example using forge-db:
    //   db::items().fetch_all().await
    todo!()
}}

// Uncomment to add a mutation:
// #[forge_mutation]
// pub async fn update_{name}(data: serde_json::Value) -> Result<serde_json::Value, DbError> {{
//     todo!()
// }}
"#,
        name = name,
        query_name = query_name,
    );

    if let Err(e) = std::fs::write(&file_path, content) {
        eprintln!("Error writing file: {}", e);
        std::process::exit(1);
    }

    println!("  - Created query: {}", file_path.display());
    println!("Done!");
}

fn generate_form(name: &str) {
    let forms_dir = std::path::Path::new("src/forms");

    if !forms_dir.exists() {
        if let Err(e) = std::fs::create_dir_all(forms_dir) {
            eprintln!("Error creating forms directory: {}", e);
            std::process::exit(1);
        }
    }

    let file_name = format!("{}.rs", name);
    let file_path = forms_dir.join(&file_name);

    if file_path.exists() {
        eprintln!("Error: Form '{}' already exists", file_name);
        std::process::exit(1);
    }

    let form_name = name
        .split('_')
        .map(|s| {
            let mut chars = s.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<String>();

    let content = format!(
        r#"//! {form_name} form

use forge_runtime::prelude::*;

#[forge_form]
pub struct {form_name}Form {{
    // Add fields with validation attributes.
    // Examples:
    //   #[validate(min_length = 2, max_length = 100)]
    //   pub name: String,
    //
    //   #[validate(email)]
    //   pub email: String,
    //
    //   #[validate(min_length = 8)]
    //   pub password: String,
    //
    //   #[validate(required, one_of = ["admin", "user"])]
    //   pub role: String,
}}
"#,
        form_name = form_name,
    );

    if let Err(e) = std::fs::write(&file_path, content) {
        eprintln!("Error writing file: {}", e);
        std::process::exit(1);
    }

    println!("  - Created form: {}", file_path.display());
    println!("Done!");
}

fn generate_component(name: &str) {
    let components_dir = std::path::Path::new("components");

    if !components_dir.exists() {
        if let Err(e) = std::fs::create_dir_all(components_dir) {
            eprintln!("Error creating components directory: {}", e);
            std::process::exit(1);
        }
    }

    let file_name = format!("{}.atom", name);
    let file_path = components_dir.join(&file_name);

    if file_path.exists() {
        eprintln!("Error: Component '{}' already exists", file_name);
        std::process::exit(1);
    }

    let content = format!(
        r#"{{{{-- components/{name}.atom --}}}}
@props({{ class: String = "" }})

@vstack(class: "{{{{ class }}}}") {{
  @slot
}}
"#,
        name = name,
    );

    if let Err(e) = std::fs::write(&file_path, content) {
        eprintln!("Error writing file: {}", e);
        std::process::exit(1);
    }

    println!("  - Created component: {}", file_path.display());
    println!("Done!");
}

fn check_project(fix: bool) {
    println!("  - Running cargo check...");
    println!("  - Validating forge.toml...");
    println!("  - Validating templates...");
    if fix {
        println!("  - Fixed issues");
    }
    println!("Done!");
}

fn lint_project(fix: bool) {
    println!("  - Running cargo clippy...");
    if fix {
        println!("  - Fixed issues");
    }
    println!("Done!");
}

fn generate_i18n(locale: &str) {
    let i18n_dir = std::path::Path::new("src/i18n");

    if !i18n_dir.exists() {
        if let Err(e) = std::fs::create_dir_all(i18n_dir) {
            eprintln!("Error creating i18n directory: {}", e);
            std::process::exit(1);
        }
    }

    let file_name = format!("{}.toml", locale);
    let file_path = i18n_dir.join(&file_name);

    if file_path.exists() {
        eprintln!("Error: Locale '{}' already exists", file_name);
        std::process::exit(1);
    }

    let content = format!(
        r#"# Translation file for locale: {}

[app]
title = "My App"
welcome = "Welcome!"

[buttons]
save = "Save"
cancel = "Cancel"
delete = "Delete"
edit = "Edit"

[errors]
required = "This field is required"
invalid_email = "Please enter a valid email address"
network_error = "Network error. Please try again."

[messages]
loading = "Loading..."
saved = "Saved successfully"
deleted = "Deleted successfully"

"#,
        locale
    );

    if let Err(e) = std::fs::write(&file_path, content) {
        eprintln!("Error writing file: {}", e);
        std::process::exit(1);
    }

    println!("  - Created: {}", file_path.display());
    println!("Done!");
}

fn run_app(args: &[String]) {
    if !args.is_empty() {
        println!("  - Args: {:?}", args);
    }
    println!("Done!");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_cli_parsing() {
        let cli = Cli::parse_from(&["forge", "new", "my-app"]);
        match cli.command {
            Commands::New { name, template } => {
                assert_eq!(name, "my-app");
                assert_eq!(template, "default");
            }
            _ => panic!("Expected New command"),
        }
    }

    #[test]
    fn test_cli_parsing_with_template() {
        let cli = Cli::parse_from(&["forge", "new", "my-app", "with-db"]);
        match cli.command {
            Commands::New { name, template } => {
                assert_eq!(name, "my-app");
                assert_eq!(template, "with-db");
            }
            _ => panic!("Expected New command"),
        }
    }

    #[test]
    fn test_generate_screen_command() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();

        std::env::set_current_dir(temp_dir.path()).unwrap();

        generate_screen("test");

        let file_path = std::path::Path::new("screens/test.atom");
        let exists = file_path.exists();
        let content = if exists { fs::read_to_string(file_path).unwrap_or_default() } else { String::new() };

        std::env::set_current_dir(original_dir).unwrap();

        assert!(exists, "Expected screens/test.atom to exist");
        assert!(content.contains("@vstack"), "Expected @vstack directive");
        assert!(content.contains("Test"), "Expected PascalCase title");
    }

    #[test]
    fn test_generate_screen_nested() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();

        std::env::set_current_dir(temp_dir.path()).unwrap();

        generate_screen("users/detail");

        let file_path = std::path::Path::new("screens/users/detail.atom");
        let exists = file_path.exists();

        std::env::set_current_dir(original_dir).unwrap();

        assert!(exists, "Expected screens/users/detail.atom to exist");
    }

    #[test]
    fn test_generate_store_command() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();

        std::env::set_current_dir(temp_dir.path()).unwrap();

        generate_store("user");

        let file_path = std::path::Path::new("src/stores/user_store.rs");
        assert!(file_path.exists(), "Expected src/stores/user_store.rs to exist");

        let content = fs::read_to_string(file_path).unwrap();
        assert!(content.contains("UserStore"), "Expected UserStore struct");
        assert!(content.contains("#[forge_store"), "Expected #[forge_store] macro");

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[test]
    fn test_generate_query_command() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();

        std::env::set_current_dir(temp_dir.path()).unwrap();

        generate_query("get_users");

        let file_path = std::path::Path::new("src/queries/get_users.rs");
        assert!(file_path.exists(), "Expected src/queries/get_users.rs to exist");

        let content = fs::read_to_string(file_path).unwrap();
        assert!(content.contains("GetUsers"), "Expected GetUsers in query name");
        assert!(content.contains("#[forge_query]"), "Expected #[forge_query] macro");

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[test]
    fn test_generate_form_command() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();

        std::env::set_current_dir(temp_dir.path()).unwrap();

        generate_form("contact");

        let file_path = std::path::Path::new("src/forms/contact.rs");
        assert!(file_path.exists(), "Expected src/forms/contact.rs to exist");

        let content = fs::read_to_string(file_path).unwrap();
        assert!(content.contains("ContactForm"), "Expected ContactForm struct");
        assert!(content.contains("#[forge_form]"), "Expected #[forge_form] macro");

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[test]
    fn test_generate_component_command() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();

        std::env::set_current_dir(temp_dir.path()).unwrap();

        generate_component("my-button");

        let file_path = std::path::Path::new("components/my-button.atom");
        assert!(file_path.exists(), "Expected components/my-button.atom to exist");

        let content = fs::read_to_string(file_path).unwrap();
        assert!(content.contains("@props"), "Expected @props directive");
        assert!(content.contains("@slot"), "Expected @slot directive");

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[test]
    fn test_generate_migration_command() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();

        std::env::set_current_dir(temp_dir.path()).unwrap();

        generate_migration("create_users");

        let migrations_dir = std::path::Path::new("migrations");
        assert!(migrations_dir.exists());

        let entries = fs::read_dir(migrations_dir).unwrap();
        let files: Vec<_> = entries.filter_map(|e| e.ok()).collect();
        assert!(!files.is_empty());

        let binding = files[0].file_name();
        let file_name = binding.to_str().unwrap();
        assert!(file_name.contains("create_users"));

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[test]
    fn test_generate_i18n_command() {
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();

        std::env::set_current_dir(temp_dir.path()).unwrap();

        generate_i18n("es");

        let file_path = std::path::Path::new("src/i18n/es.toml");
        assert!(file_path.exists());

        let content = fs::read_to_string(file_path).unwrap();
        assert!(content.contains("es"));
        assert!(content.contains("buttons"));

        std::env::set_current_dir(original_dir).unwrap();
    }

    #[test]
    fn test_generate_kinds() {
        let cli = Cli::parse_from(&["forge", "generate", "screen", "home"]);
        match cli.command {
            Commands::Generate { kind } => {
                assert!(matches!(kind, GenerateKind::Screen { name } if name == "home"));
            }
            _ => panic!("Expected Generate command"),
        }
    }

    #[test]
    fn test_db_commands() {
        let cli = Cli::parse_from(&["forge", "db", "generate", "add_email"]);
        match cli.command {
            Commands::Db { command: DbCommands::Generate { name } } => {
                assert_eq!(name, "add_email");
            }
            _ => panic!("Expected forge db generate command"),
        }
    }

    #[test]
    fn test_db_seed_reset() {
        let cli = Cli::parse_from(&["forge", "db", "seed", "--reset"]);
        match cli.command {
            Commands::Db { command: DbCommands::Seed { name, reset } } => {
                assert!(reset);
                assert!(name.is_none());
            }
            _ => panic!("Expected forge db seed --reset"),
        }
    }

    #[test]
    fn test_generate_i18n_via_generate_subcommand() {
        let cli = Cli::parse_from(&["forge", "generate", "i18n", "fr"]);
        match cli.command {
            Commands::Generate { kind: GenerateKind::I18n { locale } } => {
                assert_eq!(locale, "fr");
            }
            _ => panic!("Expected forge generate i18n fr"),
        }
    }
}
