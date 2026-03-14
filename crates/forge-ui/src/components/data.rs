//! Forge UI Components - Data Display

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvatarProps {
    pub src: Option<String>,
    pub fallback: String,
    pub size: Option<AvatarSize>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AvatarSize {
    Sm,
    Md,
    Lg,
    Xl,
}

impl Default for AvatarProps {
    fn default() -> Self {
        Self {
            src: None,
            fallback: String::new(),
            size: Some(AvatarSize::Md),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataTableProps {
    pub columns: Vec<DataColumn>,
    pub data: Vec<serde_json::Value>,
    pub sortable: Option<bool>,
    pub filterable: Option<bool>,
    pub paginated: Option<bool>,
    pub page_size: Option<usize>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataColumn {
    pub key: String,
    pub label: String,
    pub sortable: Option<bool>,
    pub filterable: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarProps {
    pub selected: Option<String>,
    pub marked_dates: Option<Vec<String>>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartProps {
    pub chart_type: ChartType,
    pub data: serde_json::Value,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ChartType {
    Line,
    Bar,
    Pie,
    Area,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeProps {
    pub nodes: Vec<TreeNode>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    pub children: Option<Vec<TreeNode>>,
    pub expanded: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineProps {
    pub events: Vec<TimelineEvent>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEvent {
    pub date: String,
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatProps {
    pub label: String,
    pub value: String,
    pub delta: Option<String>,
    pub delta_type: Option<DeltaType>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeltaType {
    Increase,
    Decrease,
    Neutral,
}
