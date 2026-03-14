//! Forge DB Full-Text Search - FTS5 support

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct FullTextSearch {
    query: String,
    table: String,
    columns: Vec<String>,
    highlight: Option<String>,
    rank_by: RankBy,
}

#[derive(Debug, Clone, Default)]
pub enum RankBy {
    #[default]
    Relevance,
    Frequency,
    Custom(String),
}

impl FullTextSearch {
    pub fn new(query: &str, table: &str, columns: &[&str]) -> Self {
        Self {
            query: query.to_string(),
            table: table.to_string(),
            columns: columns.iter().map(|s| s.to_string()).collect(),
            highlight: None,
            rank_by: RankBy::default(),
        }
    }

    pub fn highlight(mut self, column: &str) -> Self {
        self.highlight = Some(column.to_string());
        self
    }

    pub fn rank_by_relevance(mut self) -> Self {
        self.rank_by = RankBy::Relevance;
        self
    }

    pub fn rank_by_frequency(mut self) -> Self {
        self.rank_by = RankBy::Frequency;
        self
    }

    pub fn build_fts_query(&self) -> String {
        let columns = self.columns.join(", ");

        let mut sql = format!(
            "SELECT *, bm25({table}) as rank FROM {table}_fts WHERE {table}_fts MATCH ?1",
            table = self.table
        );

        match &self.rank_by {
            RankBy::Relevance => sql.push_str(" ORDER BY rank"),
            RankBy::Frequency => sql.push_str(" ORDER BY rank"),
            RankBy::Custom(expr) => sql.push_str(&format!(" ORDER BY {}", expr)),
        }

        sql
    }

    pub fn build_fts_create(&self) -> String {
        let columns = self.columns.join(", ");

        format!(
            "CREATE VIRTUAL TABLE IF NOT EXISTS {table}_fts USING fts5({columns}, content='{table}', content_rowid='id');",
            table = self.table,
            columns = columns
        )
    }

    pub fn build_fts_insert_trigger(&self) -> String {
        format!(
            "CREATE TRIGGER IF NOT EXISTS {table}_ai AFTER INSERT ON {table} BEGIN
                INSERT INTO {table}_fts(rowid, {columns}) VALUES (new.id, {columns_select});
            END;",
            table = self.table,
            columns = self.columns.join(", "),
            columns_select = self
                .columns
                .iter()
                .map(|c| format!("new.{}", c))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }

    pub fn build_fts_delete_trigger(&self) -> String {
        format!(
            "CREATE TRIGGER IF NOT EXISTS {table}_ad AFTER DELETE ON {table} BEGIN
                INSERT INTO {table}_fts({table}_fts, rowid, {columns}) VALUES('delete', old.id, {columns_select});
            END;",
            table = self.table,
            columns = self.columns.join(", "),
            columns_select = self.columns.iter().map(|c| format!("old.{}", c)).collect::<Vec<_>>().join(", ")
        )
    }

    pub fn build_fts_update_trigger(&self) -> String {
        format!(
            "CREATE TRIGGER IF NOT EXISTS {table}_au AFTER UPDATE ON {table} BEGIN
                INSERT INTO {table}_fts({table}_fts, rowid, {columns}) VALUES('delete', old.id, {columns_select});
                INSERT INTO {table}_fts(rowid, {columns}) VALUES (new.id, {columns_select_new});
            END;",
            table = self.table,
            columns = self.columns.join(", "),
            columns_select = self.columns.iter().map(|c| format!("old.{}", c)).collect::<Vec<_>>().join(", "),
            columns_select_new = self.columns.iter().map(|c| format!("new.{}", c)).collect::<Vec<_>>().join(", ")
        )
    }
}
