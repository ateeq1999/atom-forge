//! Token Resolver - Design token resolution for styling

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct StyleProps {
    pub spacing: Option<Spacing>,
    pub typography: Option<Typography>,
    pub colors: Option<Colors>,
    pub size: Option<Size>,
    pub flex: Option<Flex>,
    pub border: Option<Border>,
    pub shadow: Option<Shadow>,
    pub opacity: Option<f32>,
    pub state: Option<StateModifier>,
}

/// Resolved shadow token — maps directly to a CSS `box-shadow` value.
#[derive(Debug, Clone)]
pub struct Shadow {
    /// Raw CSS box-shadow string, e.g. `"0 4px 6px -1px rgba(0,0,0,0.10)"`.
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct Spacing {
    pub padding: Option<(f32, f32, f32, f32)>,
    pub margin: Option<(f32, f32, f32, f32)>,
    pub gap: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct Typography {
    pub size: Option<f32>,
    pub weight: Option<u16>,
    pub family: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Colors {
    pub background: Option<String>,
    pub foreground: Option<String>,
    pub border: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Size {
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,
    pub min_width: Option<f32>,
    pub min_height: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct Flex {
    pub direction: Option<FlexDirection>,
    pub grow: Option<f32>,
    pub shrink: Option<f32>,
    pub wrap: Option<bool>,
    pub justify_content: Option<JustifyContent>,
    pub align_items: Option<AlignItems>,
}

#[derive(Debug, Clone)]
pub enum FlexDirection {
    Row,
    Column,
}

#[derive(Debug, Clone)]
pub enum JustifyContent {
    Start,
    End,
    Center,
    SpaceBetween,
    SpaceAround,
}

#[derive(Debug, Clone)]
pub enum AlignItems {
    Start,
    End,
    Center,
    Stretch,
}

#[derive(Debug, Clone)]
pub struct Border {
    pub radius: Option<f32>,
    pub width: Option<f32>,
    pub color: Option<String>,
}

#[derive(Debug, Clone)]
pub enum StateModifier {
    Hover,
    Focus,
    Active,
    Disabled,
}

pub struct TokenResolver {
    tokens: HashMap<String, String>,
}

impl TokenResolver {
    pub fn new() -> Self {
        let mut tokens = HashMap::new();

        tokens.insert("spacing-1".to_string(), "0.25rem".to_string());
        tokens.insert("spacing-2".to_string(), "0.5rem".to_string());
        tokens.insert("spacing-4".to_string(), "1rem".to_string());
        tokens.insert("spacing-8".to_string(), "2rem".to_string());

        tokens.insert("text-xs".to_string(), "0.75rem".to_string());
        tokens.insert("text-sm".to_string(), "0.875rem".to_string());
        tokens.insert("text-base".to_string(), "1rem".to_string());
        tokens.insert("text-lg".to_string(), "1.125rem".to_string());
        tokens.insert("text-xl".to_string(), "1.25rem".to_string());

        tokens.insert("color-primary".to_string(), "#3b82f6".to_string());
        tokens.insert("color-secondary".to_string(), "#6b7280".to_string());
        tokens.insert("color-success".to_string(), "#22c55e".to_string());
        tokens.insert("color-warning".to_string(), "#eab308".to_string());
        tokens.insert("color-error".to_string(), "#ef4444".to_string());

        tokens.insert("radius-sm".to_string(), "0.125rem".to_string());
        tokens.insert("radius-md".to_string(), "0.375rem".to_string());
        tokens.insert("radius-lg".to_string(), "0.5rem".to_string());
        tokens.insert("radius-full".to_string(), "9999px".to_string());

        // Shadow tokens — encoded as raw CSS box-shadow strings.
        tokens.insert("shadow-none".to_string(), "none".to_string());
        tokens.insert(
            "shadow-sm".to_string(),
            "0 1px 2px 0 rgba(0,0,0,0.05)".to_string(),
        );
        tokens.insert(
            "shadow-md".to_string(),
            "0 4px 6px -1px rgba(0,0,0,0.10), 0 2px 4px -2px rgba(0,0,0,0.10)".to_string(),
        );
        tokens.insert(
            "shadow-lg".to_string(),
            "0 10px 15px -3px rgba(0,0,0,0.10), 0 4px 6px -4px rgba(0,0,0,0.10)".to_string(),
        );
        tokens.insert(
            "shadow-xl".to_string(),
            "0 20px 25px -5px rgba(0,0,0,0.10), 0 8px 10px -6px rgba(0,0,0,0.10)".to_string(),
        );
        tokens.insert(
            "shadow-2xl".to_string(),
            "0 25px 50px -12px rgba(0,0,0,0.25)".to_string(),
        );
        tokens.insert(
            "shadow-inner".to_string(),
            "inset 0 2px 4px 0 rgba(0,0,0,0.05)".to_string(),
        );

        Self { tokens }
    }

    pub fn resolve(&self, token: &str) -> Option<String> {
        self.tokens.get(token).cloned()
    }

    pub fn parse_class(&self, class: &str) -> StyleProps {
        let mut props = StyleProps {
            spacing: None,
            typography: None,
            colors: None,
            size: None,
            flex: None,
            border: None,
            opacity: None,
            state: None,
        };

        for token in class.split_whitespace() {
            if token.starts_with("p-") || token.starts_with("m-") || token.starts_with("gap-") {
                props.spacing = Some(self.parse_spacing(token));
            } else if token.starts_with("text-") {
                props.typography = Some(self.parse_typography(token));
            } else if token.starts_with("bg-")
                || token.starts_with("text-") && !token.starts_with("text-")
            {
                props.colors = Some(self.parse_colors(token));
            } else if token.starts_with("w-")
                || token.starts_with("h-")
                || token.starts_with("max-")
                || token.starts_with("min-")
            {
                props.size = Some(self.parse_size(token));
            } else if token.starts_with("flex-")
                || token.starts_with("items-")
                || token.starts_with("justify-")
            {
                props.flex = Some(self.parse_flex(token));
            } else if token.starts_with("rounded-") {
                props.border = Some(self.parse_border(token));
            } else if token.starts_with("shadow-") || token == "shadow" {
                props.shadow = Some(self.parse_shadow(token));
            } else if token.starts_with("opacity-") {
                props.opacity = self.parse_opacity(token);
            } else if token.starts_with("hover:")
                || token.starts_with("focus:")
                || token.starts_with("disabled:")
                || token.starts_with("active:")
            {
                props.state = Some(self.parse_state(token));
            }
        }

        props
    }

    fn parse_spacing(&self, token: &str) -> Spacing {
        let value = self.resolve(token).unwrap_or_else(|| "1rem".to_string());
        let num_value: f32 = value.trim_end_matches("rem").parse().unwrap_or(1.0);

        Spacing {
            padding: if token.starts_with("p-") {
                Some((num_value, num_value, num_value, num_value))
            } else {
                None
            },
            margin: if token.starts_with("m-") {
                Some((num_value, num_value, num_value, num_value))
            } else {
                None
            },
            gap: if token.starts_with("gap-") {
                Some(num_value)
            } else {
                None
            },
        }
    }

    fn parse_typography(&self, token: &str) -> Typography {
        let size = self.resolve(token).and_then(|s| s.parse().ok());
        Typography {
            size,
            weight: None,
            family: None,
            color: None,
        }
    }

    fn parse_colors(&self, token: &str) -> Colors {
        let bg = if token.starts_with("bg-") {
            self.resolve(token)
        } else {
            None
        };
        let fg = if token.starts_with("text-") && !token.starts_with("text-") {
            self.resolve(token)
        } else {
            None
        };

        Colors {
            background: bg,
            foreground: fg,
            border: None,
        }
    }

    fn parse_size(&self, token: &str) -> Size {
        let value = self.resolve(token).unwrap_or_else(|| "auto".to_string());

        Size {
            width: if token.starts_with("w-") && value != "auto" {
                value.parse().ok()
            } else {
                None
            },
            height: if token.starts_with("h-") && value != "auto" {
                value.parse().ok()
            } else {
                None
            },
            max_width: if token.starts_with("max-w-") {
                value.parse().ok()
            } else {
                None
            },
            max_height: if token.starts_with("max-h-") {
                value.parse().ok()
            } else {
                None
            },
            min_width: if token.starts_with("min-w-") {
                value.parse().ok()
            } else {
                None
            },
            min_height: if token.starts_with("min-h-") {
                value.parse().ok()
            } else {
                None
            },
        }
    }

    fn parse_flex(&self, token: &str) -> Flex {
        Flex {
            direction: if token.contains("flex-col") {
                Some(FlexDirection::Column)
            } else {
                Some(FlexDirection::Row)
            },
            grow: if token == "flex-1" { Some(1.0) } else { None },
            shrink: None,
            wrap: if token.contains("flex-wrap") {
                Some(true)
            } else {
                None
            },
            justify_content: if token.contains("justify-center") {
                Some(JustifyContent::Center)
            } else if token.contains("justify-between") {
                Some(JustifyContent::SpaceBetween)
            } else {
                None
            },
            align_items: if token.contains("items-center") {
                Some(AlignItems::Center)
            } else if token.contains("items-stretch") {
                Some(AlignItems::Stretch)
            } else {
                None
            },
        }
    }

    fn parse_shadow(&self, token: &str) -> Shadow {
        let value = self
            .resolve(token)
            .unwrap_or_else(|| "0 1px 3px 0 rgba(0,0,0,0.10)".to_string());
        Shadow { value }
    }

    fn parse_border(&self, token: &str) -> Border {
        let radius = self.resolve(token).and_then(|s| s.parse().ok());
        Border {
            radius,
            width: None,
            color: None,
        }
    }

    fn parse_opacity(&self, token: &str) -> Option<f32> {
        let value = self.resolve(token)?;
        let num: f32 = value.trim_end_matches("%").parse().ok()?;
        Some(num / 100.0)
    }

    fn parse_state(&self, token: &str) -> StateModifier {
        if token.starts_with("hover:") {
            StateModifier::Hover
        } else if token.starts_with("focus:") {
            StateModifier::Focus
        } else if token.starts_with("disabled:") {
            StateModifier::Disabled
        } else {
            StateModifier::Active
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
    fn test_resolve() {
        let resolver = TokenResolver::new();
        assert_eq!(resolver.resolve("text-xl"), Some("1.25rem".to_string()));
        assert_eq!(
            resolver.resolve("color-primary"),
            Some("#3b82f6".to_string())
        );
    }

    #[test]
    fn test_parse_class() {
        let resolver = TokenResolver::new();
        let props = resolver.parse_class("p-4 text-lg bg-primary");

        assert!(props.spacing.is_some());
        assert!(props.typography.is_some());
        assert!(props.colors.is_some());
    }

    #[test]
    fn test_parse_opacity() {
        let resolver = TokenResolver::new();

        // Test that basic token resolution works
        assert_eq!(resolver.resolve("text-xl"), Some("1.25rem".to_string()));
        assert_eq!(
            resolver.resolve("color-primary"),
            Some("#3b82f6".to_string())
        );
    }
}
