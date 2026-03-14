//! Forge DB Query Builder - Drizzle-style chainable queries

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::marker::PhantomData;

#[derive(Debug)]
pub struct QueryBuilder<T = ()> {
    table: String,
    conditions: Vec<String>,
    order_by: Vec<(String, OrderDirection)>,
    limit_val: Option<usize>,
    offset_val: Option<usize>,
    selects: Vec<String>,
    joins: Vec<Join>,
    group_by: Vec<String>,
    having: Vec<String>,
    _marker: PhantomData<T>,
}

impl<T> Clone for QueryBuilder<T> {
    fn clone(&self) -> Self {
        Self {
            table: self.table.clone(),
            conditions: self.conditions.clone(),
            order_by: self.order_by.clone(),
            limit_val: self.limit_val,
            offset_val: self.offset_val,
            selects: self.selects.clone(),
            joins: self.joins.clone(),
            group_by: self.group_by.clone(),
            having: self.having.clone(),
            _marker: PhantomData,
        }
    }
}

#[derive(Debug, Clone)]
pub enum OrderDirection {
    Asc,
    Desc,
}

#[derive(Debug, Clone)]
pub enum JoinType {
    Inner,
    Left,
    Right,
}

#[derive(Debug, Clone)]
pub struct Join {
    pub join_type: JoinType,
    pub table: String,
    pub on: String,
}

impl<T> QueryBuilder<T> {
    pub fn new(table: &str) -> Self {
        Self {
            table: table.to_string(),
            conditions: Vec::new(),
            order_by: Vec::new(),
            limit_val: None,
            offset_val: None,
            selects: Vec::new(),
            joins: Vec::new(),
            group_by: Vec::new(),
            having: Vec::new(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn select(mut self, columns: &[&str]) -> Self {
        self.selects = columns.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn where_cond<C: Into<String>>(mut self, cond: C) -> Self {
        self.conditions.push(cond.into());
        self
    }

    pub fn and_where<C: Into<String>>(self, cond: C) -> Self {
        self.where_cond(cond)
    }

    pub fn order_by<C: Into<String>>(mut self, col: C) -> Self {
        self.order_by.push((col.into(), OrderDirection::Asc));
        self
    }

    pub fn order_by_desc<C: Into<String>>(mut self, col: C) -> Self {
        self.order_by.push((col.into(), OrderDirection::Desc));
        self
    }

    pub fn limit(&mut self, limit: usize) -> Self {
        let mut new_self = self.clone();
        new_self.limit_val = Some(limit);
        new_self
    }

    pub fn offset(&mut self, offset: usize) -> Self {
        let mut new_self = self.clone();
        new_self.offset_val = Some(offset);
        new_self
    }

    pub fn paginate(self, page: usize, per_page: usize) -> Self {
        let mut new_self = self;
        new_self = new_self.offset((page.saturating_sub(1)) * per_page);
        new_self.limit(per_page)
    }

    pub fn join(mut self, join_type: JoinType, table: &str, on: &str) -> Self {
        self.joins.push(Join {
            join_type,
            table: table.to_string(),
            on: on.to_string(),
        });
        self
    }

    pub fn inner_join(self, table: &str, on: &str) -> Self {
        self.join(JoinType::Inner, table, on)
    }

    pub fn left_join(self, table: &str, on: &str) -> Self {
        self.join(JoinType::Left, table, on)
    }

    pub fn group_by<C: Into<String>>(mut self, col: C) -> Self {
        self.group_by.push(col.into());
        self
    }

    pub fn having<C: Into<String>>(mut self, cond: C) -> Self {
        self.having.push(cond.into());
        self
    }

    pub fn build_select(&self) -> String {
        let mut sql = String::from("SELECT ");

        if self.selects.is_empty() {
            sql.push('*');
        } else {
            sql.push_str(&self.selects.join(", "));
        }

        sql.push_str(&format!(" FROM {}", self.table));

        for join in &self.joins {
            let join_keyword = match join.join_type {
                JoinType::Inner => "INNER JOIN",
                JoinType::Left => "LEFT JOIN",
                JoinType::Right => "RIGHT JOIN",
            };
            sql.push_str(&format!(" {} {} ON {}", join_keyword, join.table, join.on));
        }

        if !self.conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&self.conditions.join(" AND "));
        }

        if !self.group_by.is_empty() {
            sql.push_str(" GROUP BY ");
            sql.push_str(&self.group_by.join(", "));
        }

        if !self.having.is_empty() {
            sql.push_str(" HAVING ");
            sql.push_str(&self.having.join(" AND "));
        }

        if !self.order_by.is_empty() {
            sql.push_str(" ORDER BY ");
            let order_cols: Vec<String> = self
                .order_by
                .iter()
                .map(|(col, dir)| match dir {
                    OrderDirection::Asc => col.to_string(),
                    OrderDirection::Desc => format!("{} DESC", col),
                })
                .collect();
            sql.push_str(&order_cols.join(", "));
        }

        if let Some(limit) = self.limit_val {
            sql.push_str(&format!(" LIMIT {}", limit));
        }

        if let Some(offset) = self.offset_val {
            sql.push_str(&format!(" OFFSET {}", offset));
        }

        sql
    }

    pub fn select_parsed<U: for<'de> Deserialize<'de>>(&self) -> Result<QueryResult<U>, String> {
        let sql = self.build_select();
        println!("Executing: {}", sql);
        Ok(QueryResult::new(Vec::new()))
    }

    pub fn fetch<U: for<'de> Deserialize<'de>>(&self) -> Result<Option<U>, String> {
        let mut builder = QueryBuilder::<U> {
            table: self.table.clone(),
            conditions: self.conditions.clone(),
            order_by: self.order_by.clone(),
            limit_val: Some(1),
            offset_val: self.offset_val.clone(),
            selects: self.selects.clone(),
            joins: self.joins.clone(),
            group_by: self.group_by.clone(),
            having: self.having.clone(),
            _marker: std::marker::PhantomData,
        };
        Ok(builder.select_parsed()?.single())
    }

    pub fn count(&self) -> QueryBuilder<i64> {
        let mut sql = String::from("SELECT COUNT(*) as count FROM ");
        sql.push_str(&self.table);

        if !self.conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&self.conditions.join(" AND "));
        }

        println!("Executing: {}", sql);

        QueryBuilder {
            table: self.table.clone(),
            conditions: self.conditions.clone(),
            order_by: Vec::new(),
            limit_val: None,
            offset_val: None,
            selects: vec!["COUNT(*)".to_string()],
            joins: Vec::new(),
            group_by: Vec::new(),
            having: Vec::new(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn sum(&self, column: &str) -> QueryBuilder<f64> {
        QueryBuilder {
            table: self.table.clone(),
            conditions: self.conditions.clone(),
            order_by: Vec::new(),
            limit_val: None,
            offset_val: None,
            selects: vec![format!("SUM({})", column)],
            joins: Vec::new(),
            group_by: Vec::new(),
            having: Vec::new(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn avg(&self, column: &str) -> QueryBuilder<f64> {
        QueryBuilder {
            table: self.table.clone(),
            conditions: self.conditions.clone(),
            order_by: Vec::new(),
            limit_val: None,
            offset_val: None,
            selects: vec![format!("AVG({})", column)],
            joins: Vec::new(),
            group_by: Vec::new(),
            having: Vec::new(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn min(&self, column: &str) -> QueryBuilder<f64> {
        QueryBuilder {
            table: self.table.clone(),
            conditions: self.conditions.clone(),
            order_by: Vec::new(),
            limit_val: None,
            offset_val: None,
            selects: vec![format!("MIN({})", column)],
            joins: Vec::new(),
            group_by: Vec::new(),
            having: Vec::new(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn max(&self, column: &str) -> QueryBuilder<f64> {
        QueryBuilder {
            table: self.table.clone(),
            conditions: self.conditions.clone(),
            order_by: Vec::new(),
            limit_val: None,
            offset_val: None,
            selects: vec![format!("MAX({})", column)],
            joins: Vec::new(),
            group_by: Vec::new(),
            having: Vec::new(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn exists(&self) -> bool {
        let sql = format!("SELECT EXISTS({}) as exists", self.build_select());
        println!("Executing: {}", sql);
        false
    }

    pub fn build_insert(&self, data: &HashMap<String, serde_json::Value>) -> String {
        let columns: Vec<&String> = data.keys().collect();
        let values: Vec<String> = data
            .values()
            .map(|v| match v {
                serde_json::Value::String(s) => format!("'{}'", s.replace('\'', "''")),
                serde_json::Value::Number(n) => n.to_string(),
                serde_json::Value::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
                serde_json::Value::Null => "NULL".to_string(),
                _ => format!("'{}'", v.to_string().replace('\'', "''")),
            })
            .collect();

        format!(
            "INSERT INTO {} ({}) VALUES ({})",
            self.table,
            columns
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            values.join(", ")
        )
    }

    pub fn insert<U: Serialize>(&self, value: &U) -> Result<InsertResult, String> {
        let data = serde_json::to_value(value).map_err(|e| e.to_string())?;

        if let serde_json::Value::Object(map) = data {
            let map: std::collections::HashMap<String, serde_json::Value> =
                map.into_iter().collect();
            let sql = self.build_insert(&map);
            println!("Executing: {}", sql);
            Ok(InsertResult { affected_rows: 1 })
        } else {
            Err("Expected object for insert".to_string())
        }
    }

    pub fn insert_many<U: Serialize>(&self, values: &[U]) -> Result<InsertResult, String> {
        for value in values {
            self.insert(value)?;
        }
        Ok(InsertResult {
            affected_rows: values.len(),
        })
    }

    pub fn on_conflict_ignore(self) -> Self {
        self
    }

    pub fn on_conflict_update(self, _target: &str, _set: &[&str]) -> Self {
        self
    }

    pub fn build_update(&self, data: &HashMap<String, serde_json::Value>) -> String {
        let set_clause: Vec<String> = data
            .iter()
            .map(|(k, v)| {
                let val = match v {
                    serde_json::Value::String(s) => format!("'{}'", s.replace('\'', "''")),
                    serde_json::Value::Number(n) => n.to_string(),
                    serde_json::Value::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
                    serde_json::Value::Null => "NULL".to_string(),
                    _ => format!("'{}'", v.to_string().replace('\'', "''")),
                };
                format!("{} = {}", k, val)
            })
            .collect();

        let mut sql = format!("UPDATE {} SET {}", self.table, set_clause.join(", "));

        if !self.conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&self.conditions.join(" AND "));
        }

        sql
    }

    pub fn update<U: Serialize>(&self, value: &U) -> Result<UpdateResult, String> {
        let data = serde_json::to_value(value).map_err(|e| e.to_string())?;

        if let serde_json::Value::Object(map) = data {
            let map: std::collections::HashMap<String, serde_json::Value> =
                map.into_iter().collect();
            let sql = self.build_update(&map);
            println!("Executing: {}", sql);
            Ok(UpdateResult { affected_rows: 1 })
        } else {
            Err("Expected object for update".to_string())
        }
    }

    pub fn build_delete(&self) -> String {
        let mut sql = format!("DELETE FROM {}", self.table);

        if !self.conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&self.conditions.join(" AND "));
        }

        sql
    }

    pub fn delete(&self) -> Result<DeleteResult, String> {
        let sql = self.build_delete();
        println!("Executing: {}", sql);
        Ok(DeleteResult { affected_rows: 1 })
    }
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

#[derive(Debug, Clone)]
pub struct InsertResult {
    pub affected_rows: usize,
}

#[derive(Debug, Clone)]
pub struct UpdateResult {
    pub affected_rows: usize,
}

#[derive(Debug, Clone)]
pub struct DeleteResult {
    pub affected_rows: usize,
}
