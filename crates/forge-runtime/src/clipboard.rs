//! Clipboard API for Atom Forge

use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct Clipboard {
    content: Arc<RwLock<ClipboardContent>>,
}

#[derive(Clone, Debug, Default)]
pub struct ClipboardContent {
    pub text: Option<String>,
    pub html: Option<String>,
    pub image: Option<Vec<u8>>,
}

impl Clipboard {
    pub fn new() -> Self {
        Self {
            content: Arc::new(RwLock::new(ClipboardContent::default())),
        }
    }

    pub async fn write_text(&self, text: &str) {
        let mut content = self.content.write().await;
        content.text = Some(text.to_string());
    }

    pub async fn read_text(&self) -> Option<String> {
        let content = self.content.read().await;
        content.text.clone()
    }

    pub async fn write_html(&self, html: &str) {
        let mut content = self.content.write().await;
        content.html = Some(html.to_string());
    }

    pub async fn read_html(&self) -> Option<String> {
        let content = self.content.read().await;
        content.html.clone()
    }

    pub async fn write_image(&self, data: Vec<u8>) {
        let mut content = self.content.write().await;
        content.image = Some(data);
    }

    pub async fn read_image(&self) -> Option<Vec<u8>> {
        let content = self.content.read().await;
        content.image.clone()
    }

    pub async fn clear(&self) {
        let mut content = self.content.write().await;
        *content = ClipboardContent::default();
    }

    pub async fn has_content(&self) -> bool {
        let content = self.content.read().await;
        content.text.is_some() || content.html.is_some() || content.image.is_some()
    }
}

impl Default for Clipboard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_clipboard_new() {
        let clipboard = Clipboard::new();
        assert!(clipboard.read_text().await.is_none());
    }

    #[tokio::test]
    async fn test_clipboard_write_read_text() {
        let clipboard = Clipboard::new();
        
        clipboard.write_text("Hello, World!").await;
        
        let text = clipboard.read_text().await;
        assert_eq!(text, Some("Hello, World!".to_string()));
    }

    #[tokio::test]
    async fn test_clipboard_write_read_html() {
        let clipboard = Clipboard::new();
        
        clipboard.write_html("<b>Bold</b>").await;
        
        let html = clipboard.read_html().await;
        assert_eq!(html, Some("<b>Bold</b>".to_string()));
    }

    #[tokio::test]
    async fn test_clipboard_write_read_image() {
        let clipboard = Clipboard::new();
        
        let image_data = vec![0x89, 0x50, 0x4E, 0x47]; // PNG header
        clipboard.write_image(image_data.clone()).await;
        
        let read_data = clipboard.read_image().await;
        assert_eq!(read_data, Some(image_data));
    }

    #[tokio::test]
    async fn test_clipboard_clear() {
        let clipboard = Clipboard::new();
        
        clipboard.write_text("Test").await;
        assert!(clipboard.read_text().await.is_some());
        
        clipboard.clear().await;
        assert!(clipboard.read_text().await.is_none());
    }

    #[tokio::test]
    async fn test_clipboard_has_content() {
        let clipboard = Clipboard::new();
        
        assert!(!clipboard.has_content().await);
        
        clipboard.write_text("Test").await;
        assert!(clipboard.has_content().await);
    }
}
