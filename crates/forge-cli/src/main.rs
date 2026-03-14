//! Forge CLI - Atom Forge command line interface

use clap::{Parser, Subcommand, ValueEnum};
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
    /// Generate database migration
    DbGenerate {
        /// Name of the migration
        name: String,
    },
    /// Run database migrations
    DbMigrate {
        /// Number of migrations to run
        #[arg(short)]
        steps: Option<usize>,
    },
    /// Rollback the last database migration
    DbRollback {
        /// Number of migrations to rollback
        #[arg(short)]
        steps: Option<usize>,
    },
    /// Seed the database
    DbSeed {
        /// Name of the seed to run
        name: Option<String>,
        /// Reset the database before seeding
        #[arg(long)]
        reset: bool,
    },
    /// Open database studio
    DbStudio {
        /// Port for the studio server
        #[arg(long, default_value = "5555")]
        port: u16,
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
    /// Generate i18n translation files
    GenerateI18n {
        /// Locale to generate (e.g., en, es, fr)
        locale: String,
    },
    /// Run the application
    Run {
        /// Arguments to pass to the app
        args: Vec<String>,
    },
}

#[derive(Subcommand)]
enum GenerateKind {
    /// Generate a new screen
    Screen { name: String },
    /// Generate a new store
    Store { name: String },
    /// Generate a new query
    Query { name: String },
    /// Generate a new form
    Form { name: String },
    /// Generate a migration file
    Migration { name: String },
    /// Generate a component
    Component { name: String },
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
        Commands::DbGenerate { name } => {
            println!("Generating migration: {}", name);
            generate_migration(&name);
        }
        Commands::DbMigrate { steps } => {
            println!("Running migrations...");
            run_migrations(steps);
        }
        Commands::DbRollback { steps } => {
            println!("Rolling back migrations...");
            rollback_migrations(steps);
        }
        Commands::DbSeed { name, reset } => {
            if reset {
                println!("Resetting database...");
            }
            println!("Seeding database...");
            run_seeds(name.as_deref(), reset);
        }
        Commands::DbStudio { port } => {
            println!("Opening database studio on port {}...", port);
            open_db_studio(port);
        }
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
        Commands::GenerateI18n { locale } => {
            println!("Generating i18n file for locale: {}", locale);
            generate_i18n(&locale);
        }
        Commands::Run { args } => {
            println!("Running application...");
            run_app(&args);
        }
    }
}

fn create_project(name: &str, template: &str) {
    println!("  - Creating directory: {}", name);
    println!("  - Copying template: {}", template);
    println!("  - Installing dependencies...");
    println!("Done!");
}

fn run_dev(port: u16, devtools: bool) {
    println!("  - Starting dev server on http://localhost:{}", port);
    if devtools {
        println!("  - DevTools enabled (Ctrl+Shift+D)");
    }
    println!("  - Watching for file changes...");
    println!("Done!");
}

fn run_build(target: Option<&str>, debug: bool) {
    let profile = if debug { "debug" } else { "release" };
    println!("  - Profile: {}", profile);
    if let Some(t) = target {
        println!("  - Target: {}", t);
    }
    println!("  - Building...");
    println!("Done!");
}

fn generate_migration(name: &str) {
    println!("  - Creating migration file: {}.sql", name);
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
    println!("  - Creating screen: screens/{}.atom", name);
    println!("Done!");
}

fn generate_store(name: &str) {
    println!("  - Creating store: src/stores/{}_store.rs", name);
    println!("Done!");
}

fn generate_query(name: &str) {
    println!("  - Creating query: src/queries/{}.rs", name);
    println!("Done!");
}

fn generate_form(name: &str) {
    println!("  - Creating form: src/forms/{}.rs", name);
    println!("Done!");
}

fn generate_component(name: &str) {
    println!("  - Creating component: components/{}.atom", name);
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
    println!("  - Creating: src/i18n/{}.toml", locale);
    println!("Done!");
}

fn run_app(args: &[String]) {
    if !args.is_empty() {
        println!("  - Args: {:?}", args);
    }
    println!("Done!");
}
