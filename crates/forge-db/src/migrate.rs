//! Forge DB Migrations - Schema migration management

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Migration {
    pub version: i64,
    pub name: String,
    pub sql: String,
    pub applied_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl Migration {
    pub fn new(version: i64, name: &str, sql: &str) -> Self {
        Self {
            version,
            name: name.to_string(),
            sql: sql.to_string(),
            applied_at: None,
        }
    }

    pub fn filename(&self) -> String {
        format!("{}_{}.sql", self.version, self.name.replace(' ', "_"))
    }
}

pub struct MigrationRunner {
    migrations_dir: PathBuf,
    connection: Option<rusqlite::Connection>,
}

impl MigrationRunner {
    pub fn new(migrations_dir: impl Into<String>) -> Self {
        Self {
            migrations_dir: PathBuf::from(migrations_dir.into()),
            connection: None,
        }
    }

    pub fn with_connection(mut self, conn: rusqlite::Connection) -> Self {
        self.connection = Some(conn);
        self
    }

    pub fn ensure_migrations_table(&self) -> Result<(), String> {
        if let Some(conn) = &self.connection {
            conn.execute(
                "CREATE TABLE IF NOT EXISTS _forge_schema_migrations (
                    version INTEGER PRIMARY KEY,
                    name TEXT NOT NULL,
                    sql TEXT NOT NULL,
                    applied_at INTEGER NOT NULL
                )",
                [],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn generate(&self, name: &str) -> Result<Migration, String> {
        let version = chrono::Utc::now().timestamp();

        fs::create_dir_all(&self.migrations_dir).map_err(|e| e.to_string())?;

        let migration = Migration::new(version, name, "-- Add your migration SQL here\n");

        let path = self.migrations_dir.join(migration.filename());
        fs::write(&path, &migration.sql).map_err(|e| e.to_string())?;

        Ok(migration)
    }

    pub fn pending(&self) -> Vec<Migration> {
        if self.connection.is_none() {
            return Vec::new();
        }

        let conn = self.connection.as_ref().unwrap();

        let applied: Vec<i64> = {
            let mut stmt = conn
                .prepare("SELECT version FROM _forge_schema_migrations ORDER BY version")
                .unwrap();
            stmt.query_map([], |row| row.get(0))
                .unwrap()
                .filter_map(|r| r.ok())
                .collect()
        };

        let mut pending = Vec::new();

        if let Ok(entries) = fs::read_dir(&self.migrations_dir) {
            for entry in entries.flatten() {
                if let Ok(filename) = entry.file_name().into_string() {
                    if filename.ends_with(".sql") {
                        if let Ok(content) = fs::read_to_string(entry.path()) {
                            if let Some(version) = filename.split('_').next() {
                                if let Ok(v) = version.parse::<i64>() {
                                    if !applied.contains(&v) {
                                        let name = filename
                                            .strip_prefix(&format!("{}_", v))
                                            .unwrap_or(&filename)
                                            .strip_suffix(".sql")
                                            .unwrap_or(&filename);

                                        pending.push(Migration::new(v, name, &content));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        pending.sort_by_key(|m| m.version);
        pending
    }

    pub fn migrate(&self) -> Result<Vec<Migration>, String> {
        self.ensure_migrations_table()?;

        let pending = self.pending();

        for migration in &pending {
            if let Some(conn) = &self.connection {
                conn.execute(&migration.sql, [])
                    .map_err(|e| format!("Migration {} failed: {}", migration.name, e))?;

                conn.execute(
                    "INSERT INTO _forge_schema_migrations (version, name, sql, applied_at) VALUES (?1, ?2, ?3, ?4)",
                    [
                        &migration.version.to_string(),
                        &migration.name,
                        &migration.sql,
                        &chrono::Utc::now().timestamp().to_string(),
                    ],
                ).map_err(|e| e.to_string())?;
            }
        }

        Ok(pending)
    }

    pub fn rollback(&self) -> Result<Option<Migration>, String> {
        if let Some(conn) = &self.connection {
            let last: Option<(i64, String)> = {
                let mut stmt = conn.prepare(
                    "SELECT version, sql FROM _forge_schema_migrations ORDER BY version DESC LIMIT 1"
                ).map_err(|e| e.to_string())?;

                stmt.query_row([], |row| Ok((row.get(0)?, row.get(1)?)))
                    .ok()
            };

            if let Some((version, sql)) = last {
                let rollback_sql = Self::generate_rollback(&sql)?;

                conn.execute(&rollback_sql, []).map_err(|e| e.to_string())?;

                conn.execute(
                    "DELETE FROM _forge_schema_migrations WHERE version = ?1",
                    [&version],
                )
                .map_err(|e| e.to_string())?;

                return Ok(Some(Migration::new(version, "rollback", &rollback_sql)));
            }
        }

        Ok(None)
    }

    fn generate_rollback(forward_sql: &str) -> Result<String, String> {
        let mut statements: Vec<&str> = forward_sql
            .split(';')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty() && !s.starts_with("--"))
            .collect();

        statements.reverse();

        Ok(statements.join(";\n"))
    }

    pub fn status(&self) -> MigrationStatus {
        let pending = self.pending();

        let applied: Vec<AppliedMigration> = if let Some(conn) = &self.connection {
            let mut stmt = conn.prepare(
                "SELECT version, name, applied_at FROM _forge_schema_migrations ORDER BY version"
            ).ok();

            if let Some(ref mut stmt) = stmt {
                stmt.query_map([], |row| {
                    Ok(AppliedMigration {
                        version: row.get(0)?,
                        name: row.get(1)?,
                        applied_at: chrono::DateTime::from_timestamp(row.get::<_, i64>(2)?, 0),
                    })
                })
                .ok()
                .map(|rows| rows.filter_map(|r| r.ok()).collect())
                .unwrap_or_default()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        MigrationStatus {
            applied,
            pending_count: pending.len(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppliedMigration {
    pub version: i64,
    pub name: String,
    pub applied_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug)]
pub struct MigrationStatus {
    pub applied: Vec<AppliedMigration>,
    pub pending_count: usize,
}
