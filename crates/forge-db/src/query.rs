//! Forge DB Query Builder

use serde_json::Value;

pub struct QueryBuilder {
    table: String,
    conditions: Vec<String>,
    order_by: Vec<String>,
    limit_val: Option<usize>,
    offset_val: Option<usize>,
}

impl QueryBuilder {
    pub fn new(table: &str) -> Self {
        Self {
            table: table.to_string(),
            conditions: Vec::new(),
            order_by: Vec::new(),
            limit_val: None,
            offset_val: None,
        }
    }

    pub fn where_cond(mut self, cond: impl Into<String>) -> Self {
        self.conditions.push(cond.into());
        self
    }

    pub fn order_by(mut self, col: impl Into<String>) -> Self {
        self.order_by.push(col.into());
        self
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit_val = Some(limit);
        self
    }

    pub fn offset(mut self, offset: usize) -> Self {
        self.offset_val = Some(offset);
        self
    }

    pub fn paginate(self, page: usize, per_page: usize) -> Self {
        self.offset((page.saturating_sub(1)) * per_page)
            .limit(per_page)
    }

    pub fn select<T: for<'de> Deserialize<'de>>(&self) -> Result<Vec<T>, String> {
        Ok(Vec::new())
    }

    pub fn fetch<T: for<'de> Deserialize<'de>>(&self) -> Result<Option<T>, String> {
        Ok(None)
    }

    pub fn count(&self) -> Result<i64, String> {
        Ok(0)
    }

    pub fn exists(&self) -> Result<bool, String> {
        Ok(false)
    }

    pub fn insert<T: Serialize>(&self, _value: &T) -> Result<(), String> {
        Ok(())
    }

    pub fn update<T: Serialize>(&self, _value: &T) -> Result<(), String> {
        Ok(())
    }

    pub fn delete(&self) -> Result<(), String> {
        Ok(())
    }
}
