//! Print Support for Atom Forge

use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq)]
pub enum PrintOrientation {
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PrintPaperSize {
    A4,
    A5,
    Letter,
    Legal,
    Custom { width_mm: f32, height_mm: f32 },
}

impl Default for PrintPaperSize {
    fn default() -> Self {
        PrintPaperSize::A4
    }
}

#[derive(Debug, Clone)]
pub struct PrintOptions {
    pub paper_size: PrintPaperSize,
    pub orientation: PrintOrientation,
    pub margin_mm: f32,
    pub scale: f32,
    pub background_graphics: bool,
    pub collate: bool,
    pub copies: u32,
    pub silent: bool,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            paper_size: PrintPaperSize::A4,
            orientation: PrintOrientation::Portrait,
            margin_mm: 20.0,
            scale: 1.0,
            background_graphics: true,
            collate: true,
            copies: 1,
            silent: false,
        }
    }
}

impl PrintOptions {
    pub fn with_paper_size(mut self, size: PrintPaperSize) -> Self {
        self.paper_size = size;
        self
    }

    pub fn with_orientation(mut self, orientation: PrintOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn with_margin(mut self, mm: f32) -> Self {
        self.margin_mm = mm;
        self
    }

    pub fn with_scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub fn with_background_graphics(mut self, enabled: bool) -> Self {
        self.background_graphics = enabled;
        self
    }

    pub fn with_copies(mut self, copies: u32) -> Self {
        self.copies = copies;
        self
    }

    pub fn silent(mut self) -> Self {
        self.silent = true;
        self
    }
}

#[derive(Clone)]
pub struct PrintJob {
    pub id: String,
    pub title: String,
    pub options: PrintOptions,
    pub status: PrintJobStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PrintJobStatus {
    Pending,
    Printing,
    Completed,
    Failed(String),
}

impl PrintJob {
    pub fn new(id: impl Into<String>, title: impl Into<String>, options: PrintOptions) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            options,
            status: PrintJobStatus::Pending,
        }
    }
}

#[derive(Clone)]
pub struct PrintManager {
    jobs: Arc<RwLock<Vec<PrintJob>>>,
    default_options: Arc<RwLock<PrintOptions>>,
}

impl PrintManager {
    pub fn new() -> Self {
        Self {
            jobs: Arc::new(RwLock::new(Vec::new())),
            default_options: Arc::new(RwLock::new(PrintOptions::default())),
        }
    }

    pub async fn create_job(&self, title: impl Into<String>, options: Option<PrintOptions>) -> PrintJob {
        let opts = if let Some(o) = options {
            o
        } else {
            self.default_options().await
        };
        let job = PrintJob::new(
            uuid::Uuid::new_v4().to_string(),
            title,
            opts,
        );
        
        let mut jobs = self.jobs.write().await;
        jobs.push(job.clone());
        
        job
    }

    pub async fn get_job(&self, id: &str) -> Option<PrintJob> {
        let jobs = self.jobs.read().await;
        jobs.iter().find(|j| j.id == id).cloned()
    }

    pub async fn list_jobs(&self) -> Vec<PrintJob> {
        self.jobs.read().await.clone()
    }

    pub async fn cancel_job(&self, id: &str) -> bool {
        let mut jobs = self.jobs.write().await;
        if let Some(pos) = jobs.iter().position(|j| j.id == id) {
            jobs.remove(pos);
            true
        } else {
            false
        }
    }

    pub async fn clear_completed(&self) {
        let mut jobs = self.jobs.write().await;
        jobs.retain(|j| !matches!(j.status, PrintJobStatus::Completed));
    }

    pub async fn set_default_options(&self, options: PrintOptions) {
        let mut defaults = self.default_options.write().await;
        *defaults = options;
    }

    pub async fn default_options(&self) -> PrintOptions {
        self.default_options.read().await.clone()
    }

    pub async fn get_available_printers(&self) -> Vec<PrinterInfo> {
        vec![
            PrinterInfo {
                name: "Default Printer".to_string(),
                is_default: true,
            }
        ]
    }
}

impl Default for PrintManager {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct PrinterInfo {
    pub name: String,
    pub is_default: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_options_default() {
        let options = PrintOptions::default();
        assert_eq!(options.paper_size, PrintPaperSize::A4);
        assert_eq!(options.orientation, PrintOrientation::Portrait);
        assert_eq!(options.margin_mm, 20.0);
        assert_eq!(options.copies, 1);
    }

    #[test]
    fn test_print_options_with_paper_size() {
        let options = PrintOptions::default()
            .with_paper_size(PrintPaperSize::Letter);
        assert_eq!(options.paper_size, PrintPaperSize::Letter);
    }

    #[test]
    fn test_print_options_with_orientation() {
        let options = PrintOptions::default()
            .with_orientation(PrintOrientation::Landscape);
        assert_eq!(options.orientation, PrintOrientation::Landscape);
    }

    #[test]
    fn test_print_options_with_margin() {
        let options = PrintOptions::default()
            .with_margin(15.0);
        assert_eq!(options.margin_mm, 15.0);
    }

    #[test]
    fn test_print_options_with_scale() {
        let options = PrintOptions::default()
            .with_scale(0.75);
        assert_eq!(options.scale, 0.75);
    }

    #[test]
    fn test_print_options_with_copies() {
        let options = PrintOptions::default()
            .with_copies(5);
        assert_eq!(options.copies, 5);
    }

    #[test]
    fn test_print_options_silent() {
        let options = PrintOptions::default().silent();
        assert!(options.silent);
    }

    #[tokio::test]
    async fn test_print_manager_new() {
        let manager = PrintManager::new();
        assert!(manager.list_jobs().await.is_empty());
    }

    #[tokio::test]
    async fn test_print_manager_create_job() {
        let manager = PrintManager::new();
        
        let job = manager.create_job(
            "Test Print",
            Some(PrintOptions::default().with_copies(2))
        ).await;
        
        assert_eq!(job.title, "Test Print");
        assert_eq!(job.options.copies, 2);
        
        let jobs = manager.list_jobs().await;
        assert_eq!(jobs.len(), 1);
    }

    #[tokio::test]
    async fn test_print_manager_get_job() {
        let manager = PrintManager::new();
        
        let job = manager.create_job("Test", None).await;
        
        let found = manager.get_job(&job.id).await;
        assert!(found.is_some());
        
        let not_found = manager.get_job("nonexistent").await;
        assert!(not_found.is_none());
    }

    #[tokio::test]
    async fn test_print_manager_cancel_job() {
        let manager = PrintManager::new();
        
        let job = manager.create_job("Test", None).await;
        assert_eq!(manager.list_jobs().await.len(), 1);
        
        let cancelled = manager.cancel_job(&job.id).await;
        assert!(cancelled);
        assert!(manager.list_jobs().await.is_empty());
    }

    #[tokio::test]
    async fn test_print_manager_clear_completed() {
        let manager = PrintManager::new();
        
        manager.create_job("Test1", None).await;
        manager.create_job("Test2", None).await;
        
        {
            let mut jobs = manager.jobs.write().await;
            if let Some(job) = jobs.get_mut(0) {
                job.status = PrintJobStatus::Completed;
            }
        }
        
        manager.clear_completed().await;
        
        let jobs = manager.list_jobs().await;
        assert_eq!(jobs.len(), 1);
    }

    #[tokio::test]
    async fn test_print_manager_default_options() {
        let manager = PrintManager::new();
        
        let defaults = manager.default_options().await;
        assert_eq!(defaults.copies, 1);
        
        manager.set_default_options(
            PrintOptions::default().with_copies(3)
        ).await;
        
        let new_defaults = manager.default_options().await;
        assert_eq!(new_defaults.copies, 3);
    }

    #[tokio::test]
    async fn test_print_manager_get_available_printers() {
        let manager = PrintManager::new();
        
        let printers = manager.get_available_printers().await;
        assert!(!printers.is_empty());
        assert!(printers[0].is_default);
    }
}
