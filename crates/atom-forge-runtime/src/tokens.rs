//! Design token resolver - Parses utility classes into layout/styles

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenResolver;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StyleProps {
    pub padding: Option<Rect<f32>>,
    pub margin: Option<Rect<f32>>,
    pub gap: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,
    pub min_width: Option<f32>,
    pub min_height: Option<f32>,
    pub color: Option<ColorValue>,
    pub background_color: Option<ColorValue>,
    pub border_color: Option<ColorValue>,
    pub font_size: Option<f32>,
    pub font_weight: Option<u16>,
    pub border_radius: Option<f32>,
    pub opacity: Option<f32>,
    pub flex_grow: Option<f32>,
    pub flex_shrink: Option<f32>,
    pub align_items: Option<AlignItems>,
    pub justify_content: Option<JustifyContent>,
    pub display: Option<Display>,
    pub position: Option<Position>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rect<T> {
    pub top: T,
    pub right: T,
    pub bottom: T,
    pub left: T,
}

impl<T: Default> Default for Rect<T> {
    fn default() -> Self {
        Self {
            top: T::default(),
            right: T::default(),
            bottom: T::default(),
            left: T::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorValue {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlignItems {
    Start,
    End,
    Center,
    Baseline,
    Stretch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JustifyContent {
    Start,
    End,
    Center,
    Between,
    Around,
    Evenly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Display {
    Flex,
    Grid,
    Block,
    Inline,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Position {
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

impl TokenResolver {
    pub fn new() -> Self {
        Self
    }

    pub fn resolve(&self, class: &str) -> StyleProps {
        let mut props = StyleProps::default();

        for token in class.split_whitespace() {
            self.apply_token(token, &mut props);
        }

        props
    }

    fn apply_token(&self, token: &str, props: &mut StyleProps) {
        if let Some(val) = self.parse_spacing(token, "p-") {
            props.padding = Some(val);
        } else if let Some(val) = self.parse_spacing(token, "m-") {
            props.margin = Some(val);
        } else if let Some(gap) = self.parse_single_value(token, "gap-") {
            props.gap = Some(gap);
        } else if let Some(val) = self.parse_size(token, "w-") {
            props.width = Some(val);
        } else if let Some(val) = self.parse_size(token, "h-") {
            props.height = Some(val);
        } else if let Some(val) = self.parse_size(token, "max-w-") {
            props.max_width = Some(val);
        } else if let Some(val) = self.parse_size(token, "min-w-") {
            props.min_width = Some(val);
        } else if let Some(val) = self.parse_size(token, "max-h-") {
            props.max_height = Some(val);
        } else if let Some(val) = self.parse_size(token, "min-h-") {
            props.min_height = Some(val);
        } else if let Some(val) = self.parse_single_value(token, "rounded-") {
            props.border_radius = Some(val);
        } else if let Some(val) = self.parse_single_value(token, "opacity-") {
            props.opacity = Some(val / 100.0);
        } else if let Some(val) = self.parse_flex(token, "flex-") {
            props.flex_grow = Some(val);
        } else if let Some(align) = self.parse_align(token, "items-") {
            props.align_items = Some(align);
        } else if let Some(justify) = self.parse_justify(token, "justify-") {
            props.justify_content = Some(justify);
        } else if token == "flex" {
            props.display = Some(Display::Flex);
        } else if token == "grid" {
            props.display = Some(Display::Grid);
        } else if token == "hidden" || token == "none" {
            props.display = Some(Display::None);
        }
    }

    fn parse_spacing(&self, token: &str, prefix: &str) -> Option<Rect<f32>> {
        if !token.starts_with(prefix) {
            return None;
        }

        let val = self.token_to_px(&token[prefix.len()])?;
        Some(Rect {
            top: val,
            right: val,
            bottom: val,
            left: val,
        })
    }

    fn parse_size(&self, token: &str, prefix: &str) -> Option<f32> {
        if !token.starts_with(prefix) {
            return None;
        }
        self.token_to_px(&token[prefix.len()])
    }

    fn parse_single_value(&self, token: &str, prefix: &str) -> Option<f32> {
        if !token.starts_with(prefix) {
            return None;
        }
        self.token_to_px(&token[prefix.len()])
    }

    fn parse_flex(&self, token: &str, prefix: &str) -> Option<f32> {
        if !token.starts_with(prefix) {
            return None;
        }

        let val = &token[prefix.len()];
        if val == "1" {
            Some(1.0)
        } else {
            None
        }
    }

    fn parse_align(&self, token: &str, prefix: &str) -> Option<AlignItems> {
        if !token.starts_with(prefix) {
            return None;
        }

        match &token[prefix.len()] {
            "start" => Some(AlignItems::Start),
            "end" => Some(AlignItems::End),
            "center" => Some(AlignItems::Center),
            "baseline" => Some(AlignItems::Baseline),
            "stretch" => Some(AlignItems::Stretch),
            _ => None,
        }
    }

    fn parse_justify(&self, token: &str, prefix: &str) -> Option<JustifyContent> {
        if !token.starts_with(prefix) {
            return None;
        }

        match &token[prefix.len()] {
            "start" => Some(JustifyContent::Start),
            "end" => Some(JustifyContent::End),
            "center" => Some(JustifyContent::Center),
            "between" => Some(JustifyContent::Between),
            "around" => Some(JustifyContent::Around),
            _ => None,
        }
    }

    fn token_to_px(&self, val: &str) -> Option<f32> {
        match val {
            "0" => Some(0.0),
            "1" => Some(4.0),
            "2" => Some(8.0),
            "3" => Some(12.0),
            "4" => Some(16.0),
            "5" => Some(20.0),
            "6" => Some(24.0),
            "8" => Some(32.0),
            "10" => Some(40.0),
            "12" => Some(48.0),
            "16" => Some(64.0),
            "full" => Some(100.0),
            "auto" => Some(0.0),
            _ => None,
        }
    }
}

impl Default for TokenResolver {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_padding() {
        let resolver = TokenResolver::new();
        let props = resolver.resolve("p-4");

        assert!(props.padding.is_some());
        let padding = props.padding.unwrap();
        assert_eq!(padding.top, 16.0);
    }

    #[test]
    fn test_resolve_flex() {
        let resolver = TokenResolver::new();
        let props = resolver.resolve("flex flex-1");

        assert!(matches!(props.display, Some(Display::Flex)));
        assert_eq!(props.flex_grow, Some(1.0));
    }

    #[test]
    fn test_resolve_spacing() {
        let resolver = TokenResolver::new();
        let props = resolver.resolve("p-4 m-2 gap-4");

        assert!(props.padding.is_some());
        assert!(props.margin.is_some());
        assert_eq!(props.gap, Some(16.0));
    }
}
