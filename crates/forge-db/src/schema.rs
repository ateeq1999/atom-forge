//! Forge DB Schema - Drizzle-style table definitions

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
    pub primary_key: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub name: String,
    pub type_: ColumnType,
    pub nullable: bool,
    pub primary_key: bool,
    pub default: Option<String>,
    pub unique: bool,
    pub references: Option<ForeignKey>,
    pub searchable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForeignKey {
    pub table: String,
    pub column: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ColumnType {
    Text,
    Integer,
    BigInt,
    Float,
    Double,
    Boolean,
    Timestamp,
    Timestamptz,
    Uuid,
    Json,
    Jsonb,
    Blob,
}

impl ColumnType {
    pub fn to_sql(&self) -> &str {
        match self {
            ColumnType::Text => "TEXT",
            ColumnType::Integer => "INTEGER",
            ColumnType::BigInt => "BIGINT",
            ColumnType::Float => "REAL",
            ColumnType::Double => "DOUBLE",
            ColumnType::Boolean => "BOOLEAN",
            ColumnType::Timestamp => "TIMESTAMP",
            ColumnType::Timestamptz => "TIMESTAMPTZ",
            ColumnType::Uuid => "UUID",
            ColumnType::Json => "JSON",
            ColumnType::Jsonb => "JSONB",
            ColumnType::Blob => "BLOB",
        }
    }
}

pub trait TableDef: Sized {
    fn table_name() -> &'static str;
    fn columns() -> Vec<Column>;
    fn new() -> Self;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewRow<T> {
    pub data: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRow<T> {
    pub data: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult<T> {
    pub rows: Vec<T>,
    pub affected_count: usize,
}

impl<T> QueryResult<T> {
    pub fn new(rows: Vec<T>) -> Self {
        Self {
            affected_count: rows.len(),
            rows,
        }
    }

    pub fn single(self) -> Option<T> {
        self.rows.into_iter().next()
    }
}
