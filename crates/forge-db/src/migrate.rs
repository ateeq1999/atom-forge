//! Forge DB Migrations

use std::path::Path;

pub struct Migration {
    pub version: i64,
    pub name: String,
    pub sql: String,
}

pub struct MigrationRunner {
    migrations_dir: String,
}

impl MigrationRunner {
    pub fn new(migrations_dir: impl Into<String>) -> Self {
        Self {
            migrations_dir: migrations_dir.into(),
        }
    }

    pub fn generate(name: &str) -> Result<Migration, String> {
        Ok(Migration {
            version: chrono::Utc::now().timestamp(),
            name: name.to_string(),
            sql: String::new(),
        })
    }

    pub fn migrate(&self) -> Result<(), String> {
        Ok(())
    }

    pub fn rollback(&self) -> Result<(), String> {
        Ok(())
    }

    pub fn pending(&self) -> Vec<Migration> {
        Vec::new()
    }
}
