//! Forge UI Components - Navigation

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabsProps {
    pub tabs: Vec<Tab>,
    pub default_tab: Option<usize>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tab {
    pub id: String,
    pub label: String,
    pub disabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreadcrumbProps {
    pub items: Vec<BreadcrumbItem>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreadcrumbItem {
    pub label: String,
    pub href: Option<String>,
    pub current: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationProps {
    pub total: usize,
    pub page: usize,
    pub page_size: usize,
    pub class: Option<String>,
}

impl Default for PaginationProps {
    fn default() -> Self {
        Self {
            total: 0,
            page: 1,
            page_size: 10,
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidebarProps {
    pub items: Vec<SidebarItem>,
    pub collapsible: Option<bool>,
    pub collapsed: Option<bool>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidebarItem {
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
    pub href: Option<String>,
    pub children: Option<Vec<SidebarItem>>,
    pub badge: Option<String>,
}

impl Default for SidebarProps {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            collapsible: Some(true),
            collapsed: Some(false),
            class: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenubarProps {
    pub items: Vec<MenubarItem>,
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenubarItem {
    pub label: String,
    pub shortcut: Option<String>,
    pub disabled: Option<bool>,
    pub divider: Option<bool>,
    pub children: Option<Vec<MenubarItem>>,
}
