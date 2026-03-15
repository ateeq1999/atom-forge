use anyhow::Result;
use cosmic_text::{Attrs, Buffer, Color as CosmicColor, Family, FontSystem, Metrics, Shaping, SwashCache, Weight};

pub struct TextRenderer {
    font_system: FontSystem,
    swash_cache: SwashCache,
}

impl TextRenderer {
    pub fn new() -> Self {
        let font_system = FontSystem::new();
        let swash_cache = SwashCache::new();

        Self {
            font_system,
            swash_cache,
        }
    }

    pub fn with_fonts() -> Self {
        let font_system = FontSystem::new();
        let swash_cache = SwashCache::new();

        Self {
            font_system,
            swash_cache,
        }
    }

    pub fn render_text(
        &mut self,
        text: &str,
        _x: i32,
        _y: i32,
        font_size: f32,
        color: [u8; 4],
    ) -> Result<TextRenderJob> {
        let metrics = Metrics::new(font_size, font_size);
        let mut buffer = Buffer::new_empty(metrics);
        buffer.set_metrics(&mut self.font_system, metrics);

        let cosmic_color = CosmicColor::rgba(color[0], color[1], color[2], color[3]);

        let attrs = Attrs::new()
            .family(Family::SansSerif)
            .weight(Weight::NORMAL)
            .color(cosmic_color);

        buffer.set_text(&mut self.font_system, text, attrs, Shaping::Advanced);
        buffer.shape_until_scroll(&mut self.font_system, false);

        Ok(TextRenderJob { buffer })
    }

    pub fn font_system(&self) -> &FontSystem {
        &self.font_system
    }

    pub fn measure_text(&mut self, text: &str, font_size: f32) -> (f32, f32) {
        let metrics = Metrics::new(font_size, font_size);
        let mut buffer = Buffer::new_empty(metrics);
        buffer.set_metrics(&mut self.font_system, metrics);

        let attrs = Attrs::new()
            .family(Family::SansSerif)
            .weight(Weight::NORMAL);

        buffer.set_text(&mut self.font_system, text, attrs, Shaping::Advanced);
        buffer.shape_until_scroll(&mut self.font_system, false);

        let width = buffer.layout_runs().map(|r| r.line_w).fold(0.0_f32, f32::max);
        let height = buffer.layout_runs().count() as f32 * font_size;

        (width, height)
    }
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new()
    }
}

pub struct TextRenderJob {
    buffer: cosmic_text::Buffer,
}

impl TextRenderJob {
    pub fn width(&self) -> f32 {
        self.buffer.layout_runs().map(|r| r.line_w).fold(0.0_f32, f32::max)
    }

    pub fn height(&self) -> f32 {
        // We don't have font_size here, but we can use metrics line_height
        let metrics = self.buffer.metrics();
        self.buffer.layout_runs().count() as f32 * metrics.line_height
    }
}

pub struct TextMetrics {
    pub width: f32,
    pub height: f32,
    pub ascent: f32,
    pub descent: f32,
}

impl TextMetrics {
    pub fn new(width: f32, height: f32, ascent: f32, descent: f32) -> Self {
        Self {
            width,
            height,
            ascent,
            descent,
        }
    }
}

pub fn measure_text(text: &str, font_size: f32) -> TextMetrics {
    let mut renderer = TextRenderer::new();
    let (width, height) = renderer.measure_text(text, font_size);

    TextMetrics {
        width,
        height,
        ascent: font_size * 0.8,
        descent: font_size * 0.2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_renderer_creation() {
        let _renderer = TextRenderer::new();
        // Just verify renderer can be created
    }

    #[test]
    fn test_text_metrics() {
        let metrics = measure_text("Hello", 16.0);
        assert!(metrics.width >= 0.0);
        assert!(metrics.height >= 0.0);
    }

    #[test]
    fn test_measure_empty_text() {
        let metrics = measure_text("", 16.0);
        assert_eq!(metrics.width, 0.0);
    }

    #[test]
    fn test_measure_longer_text() {
        let short = measure_text("Hi", 16.0);
        let long = measure_text("Hello World", 16.0);
        assert!(long.width >= short.width);
    }
}
