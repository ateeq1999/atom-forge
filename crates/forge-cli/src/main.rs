//! Forge CLI - Atom Forge command line interface

use clap::{Parser, Subcommand};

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
    New { name: String },
    /// Run the application in development mode with hot reload
    Dev,
    /// Build the application for release
    Build,
    /// Generate database migration
    DbGenerate,
    /// Run database migrations
    DbMigrate,
    /// Rollback the last database migration
    DbRollback,
    /// Seed the database
    DbSeed,
    /// Open database studio
    DbStudio,
    /// Add a component to the project
    Add { component: String },
    /// List available components
    List,
    /// Generate code (screen, store, query, form, component)
    Generate {
        #[command(subcommand)]
        kind: GenerateKind,
    },
    /// Validate the project
    Check,
    /// Lint the project
    Lint,
}

#[derive(Subcommand)]
enum GenerateKind {
    Screen { name: String },
    Store { name: String },
    Query { name: String },
    Form { name: String },
    Migration { name: String },
    Component { name: String },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::New { name } => {
            println!("Creating new Atom Forge project: {}", name);
        }
        Commands::Dev => {
            println!("Running in development mode...");
        }
        Commands::Build => {
            println!("Building release...");
        }
        Commands::DbGenerate => {
            println!("Generating migration...");
        }
        Commands::DbMigrate => {
            println!("Running migrations...");
        }
        Commands::DbRollback => {
            println!("Rolling back migration...");
        }
        Commands::DbSeed => {
            println!("Seeding database...");
        }
        Commands::DbStudio => {
            println!("Opening database studio...");
        }
        Commands::Add { component } => {
            println!("Adding component: {}", component);
        }
        Commands::List => {
            println!("Available Forge UI components:");
            println!("  - button");
            println!("  - input");
            println!("  - card");
            // ... more components
        }
        Commands::Generate { kind } => match kind {
            GenerateKind::Screen { name } => println!("Generating screen: {}", name),
            GenerateKind::Store { name } => println!("Generating store: {}", name),
            GenerateKind::Query { name } => println!("Generating query: {}", name),
            GenerateKind::Form { name } => println!("Generating form: {}", name),
            GenerateKind::Migration { name } => println!("Generating migration: {}", name),
            GenerateKind::Component { name } => println!("Generating component: {}", name),
        },
        Commands::Check => {
            println!("Checking project...");
        }
        Commands::Lint => {
            println!("Linting project...");
        }
    }
}
