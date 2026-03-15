//! PDF Export for Atom Forge

use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq)]
pub enum PdfPaperSize {
    A4,
    A5,
    Letter,
    Legal,
    Custom { width_mm: f32, height_mm: f32 },
}

impl Default for PdfPaperSize {
    fn default() -> Self {
        PdfPaperSize::A4
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PdfOrientation {
    Portrait,
    Landscape,
}

impl Default for PdfOrientation {
    fn default() -> Self {
        PdfOrientation::Portrait
    }
}

#[derive(Debug, Clone)]
pub struct PdfOptions {
    pub paper_size: PdfPaperSize,
    pub orientation: PdfOrientation,
    pub margin_mm: f32,
    pub compress: bool,
    pub embed_fonts: bool,
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Vec<String>,
}

impl Default for PdfOptions {
    fn default() -> Self {
        Self {
            paper_size: PdfPaperSize::A4,
            orientation: PdfOrientation::Portrait,
            margin_mm: 20.0,
            compress: true,
            embed_fonts: true,
            title: None,
            author: None,
            subject: None,
            keywords: Vec::new(),
        }
    }
}

impl PdfOptions {
    pub fn with_paper_size(mut self, size: PdfPaperSize) -> Self {
        self.paper_size = size;
        self
    }

    pub fn with_orientation(mut self, orientation: PdfOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn with_margin(mut self, mm: f32) -> Self {
        self.margin_mm = mm;
        self
    }

    pub fn with_compress(mut self, compress: bool) -> Self {
        self.compress = compress;
        self
    }

    pub fn with_embed_fonts(mut self, embed: bool) -> Self {
        self.embed_fonts = embed;
        self
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn with_author(mut self, author: impl Into<String>) -> Self {
        self.author = Some(author.into());
        self
    }

    pub fn with_subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    pub fn with_keywords(mut self, keywords: Vec<String>) -> Self {
        self.keywords = keywords;
        self
    }
}

#[derive(Debug, Clone)]
pub struct PdfDocument {
    pub id: String,
    pub title: String,
    pub options: PdfOptions,
    pub pages: Vec<PdfPage>,
    pub created_at: u64,
}

#[derive(Debug, Clone)]
pub struct PdfPage {
    pub page_number: u32,
    pub width_mm: f32,
    pub height_mm: f32,
    pub content: PdfPageContent,
}

#[derive(Debug, Clone)]
pub enum PdfPageContent {
    Empty,
    Html(String),
    Image { data: Vec<u8>, format: String },
    Text { content: String, font_size: f32 },
}

impl PdfDocument {
    pub fn new(id: impl Into<String>, title: impl Into<String>, options: PdfOptions) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            options,
            pages: Vec::new(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }

    pub fn add_page(&mut self, content: PdfPageContent) {
        let (width, height) = self.options.dimensions_mm();
        let page = PdfPage {
            page_number: self.pages.len() as u32 + 1,
            width_mm: width,
            height_mm: height,
            content,
        };
        self.pages.push(page);
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }
}

impl PdfOptions {
    pub fn dimensions_mm(&self) -> (f32, f32) {
        let (w, h) = match self.paper_size {
            PdfPaperSize::A4 => (210.0, 297.0),
            PdfPaperSize::A5 => (148.0, 210.0),
            PdfPaperSize::Letter => (215.9, 279.4),
            PdfPaperSize::Legal => (215.9, 355.6),
            PdfPaperSize::Custom { width_mm, height_mm } => (width_mm, height_mm),
        };

        match self.orientation {
            PdfOrientation::Portrait => (w, h),
            PdfOrientation::Landscape => (h, w),
        }
    }
}

#[derive(Clone)]
pub struct PdfExporter {
    documents: Arc<RwLock<Vec<PdfDocument>>>,
    default_options: Arc<RwLock<PdfOptions>>,
}

impl PdfExporter {
    pub fn new() -> Self {
        Self {
            documents: Arc::new(RwLock::new(Vec::new())),
            default_options: Arc::new(RwLock::new(PdfOptions::default())),
        }
    }

    pub async fn create_document(&self, title: impl Into<String>, options: Option<PdfOptions>) -> PdfDocument {
        let opts = if let Some(o) = options {
            o
        } else {
            self.default_options().await
        };
        let doc = PdfDocument::new(
            uuid::Uuid::new_v4().to_string(),
            title,
            opts,
        );
        
        let mut docs = self.documents.write().await;
        docs.push(doc.clone());
        
        doc
    }

    pub async fn get_document(&self, id: &str) -> Option<PdfDocument> {
        let docs = self.documents.read().await;
        docs.iter().find(|d| d.id == id).cloned()
    }

    pub async fn list_documents(&self) -> Vec<PdfDocument> {
        self.documents.read().await.clone()
    }

    pub async fn delete_document(&self, id: &str) -> bool {
        let mut docs = self.documents.write().await;
        if let Some(pos) = docs.iter().position(|d| d.id == id) {
            docs.remove(pos);
            true
        } else {
            false
        }
    }

    pub async fn export_to_bytes(&self, id: &str) -> Option<Vec<u8>> {
        let doc = self.get_document(id).await?;
        
        let mut pdf_data = Vec::new();
        
        pdf_data.extend_from_slice(b"%PDF-1.4\n");
        
        for (i, page) in doc.pages.iter().enumerate() {
            pdf_data.push(b'\n');
            pdf_data.extend_from_slice(format!("Page {}: {}x{}mm\n", 
                i + 1, 
                page.width_mm, 
                page.height_mm
            ).as_bytes());
        }
        
        pdf_data.extend_from_slice(b"\n%%EOF\n");
        
        Some(pdf_data)
    }

    pub async fn set_default_options(&self, options: PdfOptions) {
        let mut defaults = self.default_options.write().await;
        *defaults = options;
    }

    pub async fn default_options(&self) -> PdfOptions {
        self.default_options.read().await.clone()
    }
}

impl Default for PdfExporter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdf_options_default() {
        let options = PdfOptions::default();
        assert_eq!(options.paper_size, PdfPaperSize::A4);
        assert_eq!(options.orientation, PdfOrientation::Portrait);
        assert_eq!(options.margin_mm, 20.0);
        assert!(options.compress);
        assert!(options.embed_fonts);
    }

    #[test]
    fn test_pdf_options_with_paper_size() {
        let options = PdfOptions::default()
            .with_paper_size(PdfPaperSize::Letter);
        assert_eq!(options.paper_size, PdfPaperSize::Letter);
    }

    #[test]
    fn test_pdf_options_with_orientation() {
        let options = PdfOptions::default()
            .with_orientation(PdfOrientation::Landscape);
        assert_eq!(options.orientation, PdfOrientation::Landscape);
    }

    #[test]
    fn test_pdf_options_with_margin() {
        let options = PdfOptions::default()
            .with_margin(15.0);
        assert_eq!(options.margin_mm, 15.0);
    }

    #[test]
    fn test_pdf_options_with_compress() {
        let options = PdfOptions::default()
            .with_compress(false);
        assert!(!options.compress);
    }

    #[test]
    fn test_pdf_options_with_embed_fonts() {
        let options = PdfOptions::default()
            .with_embed_fonts(false);
        assert!(!options.embed_fonts);
    }

    #[test]
    fn test_pdf_options_with_title() {
        let options = PdfOptions::default()
            .with_title("My Document");
        assert_eq!(options.title, Some("My Document".to_string()));
    }

    #[test]
    fn test_pdf_options_with_author() {
        let options = PdfOptions::default()
            .with_author("John Doe");
        assert_eq!(options.author, Some("John Doe".to_string()));
    }

    #[test]
    fn test_pdf_options_dimensions_a4_portrait() {
        let options = PdfOptions::default()
            .with_paper_size(PdfPaperSize::A4)
            .with_orientation(PdfOrientation::Portrait);
        
        let (w, h) = options.dimensions_mm();
        assert!((w - 210.0).abs() < 0.1);
        assert!((h - 297.0).abs() < 0.1);
    }

    #[test]
    fn test_pdf_options_dimensions_a4_landscape() {
        let options = PdfOptions::default()
            .with_paper_size(PdfPaperSize::A4)
            .with_orientation(PdfOrientation::Landscape);
        
        let (w, h) = options.dimensions_mm();
        assert!((w - 297.0).abs() < 0.1);
        assert!((h - 210.0).abs() < 0.1);
    }

    #[test]
    fn test_pdf_options_dimensions_custom() {
        let options = PdfOptions::default()
            .with_paper_size(PdfPaperSize::Custom { width_mm: 100.0, height_mm: 150.0 });
        
        let (w, h) = options.dimensions_mm();
        assert!((w - 100.0).abs() < 0.1);
        assert!((h - 150.0).abs() < 0.1);
    }

    #[tokio::test]
    async fn test_pdf_exporter_new() {
        let exporter = PdfExporter::new();
        assert!(exporter.list_documents().await.is_empty());
    }

    #[tokio::test]
    async fn test_pdf_exporter_create_document() {
        let exporter = PdfExporter::new();
        
        let doc = exporter.create_document(
            "Test Document",
            Some(PdfOptions::default().with_title("Custom Title"))
        ).await;
        
        assert_eq!(doc.title, "Test Document");
        
        let docs = exporter.list_documents().await;
        assert_eq!(docs.len(), 1);
    }

    #[tokio::test]
    async fn test_pdf_exporter_get_document() {
        let exporter = PdfExporter::new();
        
        let doc = exporter.create_document("Test", None).await;
        
        let found = exporter.get_document(&doc.id).await;
        assert!(found.is_some());
        
        let not_found = exporter.get_document("nonexistent").await;
        assert!(not_found.is_none());
    }

    #[tokio::test]
    async fn test_pdf_exporter_delete_document() {
        let exporter = PdfExporter::new();
        
        let doc = exporter.create_document("Test", None).await;
        assert_eq!(exporter.list_documents().await.len(), 1);
        
        let deleted = exporter.delete_document(&doc.id).await;
        assert!(deleted);
        assert!(exporter.list_documents().await.is_empty());
    }

    #[tokio::test]
    async fn test_pdf_exporter_export_to_bytes() {
        let exporter = PdfExporter::new();
        
        let doc = exporter.create_document("Test", None).await;
        {
            let mut doc_mut = exporter.documents.write().await;
            if let Some(d) = doc_mut.get_mut(0) {
                d.add_page(PdfPageContent::Empty);
            }
        }
        
        let bytes = exporter.export_to_bytes(&doc.id).await;
        assert!(bytes.is_some());
        let data = bytes.unwrap();
        assert!(!data.is_empty());
    }

    #[tokio::test]
    async fn test_pdf_exporter_default_options() {
        let exporter = PdfExporter::new();
        
        let defaults = exporter.default_options().await;
        assert_eq!(defaults.margin_mm, 20.0);
        
        exporter.set_default_options(
            PdfOptions::default().with_margin(30.0)
        ).await;
        
        let new_defaults = exporter.default_options().await;
        assert_eq!(new_defaults.margin_mm, 30.0);
    }

    #[tokio::test]
    async fn test_pdf_document_page_count() {
        let exporter = PdfExporter::new();
        
        let mut doc = exporter.create_document("Test", None).await;
        assert_eq!(doc.page_count(), 0);
        
        doc.add_page(PdfPageContent::Empty);
        assert_eq!(doc.page_count(), 1);
        
        doc.add_page(PdfPageContent::Text { 
            content: "Hello".to_string(), 
            font_size: 12.0 
        });
        assert_eq!(doc.page_count(), 2);
    }
}
