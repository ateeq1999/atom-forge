//! Theme system - Colors, typography, and spacing

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub radius: f32,
    pub colors: ThemeColors,
    pub typography: TypographyTheme,
    pub spacing: SpacingTheme,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    pub light: ColorPalette,
    pub dark: ColorPalette,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorPalette {
    pub background: Rgba,
    pub foreground: Rgba,
    pub primary: Rgba,
    pub primary_fg: Rgba,
    pub muted: Rgba,
    pub muted_fg: Rgba,
    pub accent: Rgba,
    pub destructive: Rgba,
    pub border: Rgba,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim_start_matches('#');
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(Self { r, g, b, a: 255 })
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some(Self { r, g, b, a })
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypographyTheme {
    pub font_family: String,
    pub font_size_base: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpacingTheme {
    pub unit: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            radius: 8.0,
            colors: ThemeColors {
                light: ColorPalette {
                    background: Rgba::new(255, 255, 255, 255),
                    foreground: Rgba::new(10, 10, 10, 255),
                    primary: Rgba::new(24, 24, 27, 255),
                    primary_fg: Rgba::new(250, 250, 250, 255),
                    muted: Rgba::new(244, 244, 245, 255),
                    muted_fg: Rgba::new(113, 113, 122, 255),
                    accent: Rgba::new(244, 244, 245, 255),
                    destructive: Rgba::new(239, 68, 68, 255),
                    border: Rgba::new(228, 228, 231, 255),
                },
                dark: ColorPalette {
                    background: Rgba::new(9, 9, 11, 255),
                    foreground: Rgba::new(250, 250, 250, 255),
                    primary: Rgba::new(250, 250, 250, 255),
                    primary_fg: Rgba::new(24, 24, 27, 255),
                    muted: Rgba::new(39, 39, 42, 255),
                    muted_fg: Rgba::new(161, 161, 170, 255),
                    accent: Rgba::new(39, 39, 42, 255),
                    destructive: Rgba::new(127, 29, 29, 255),
                    border: Rgba::new(39, 39, 42, 255),
                },
            },
            typography: TypographyTheme {
                font_family: "system-ui".to_string(),
                font_size_base: 16.0,
            },
            spacing: SpacingTheme { unit: 4.0 },
        }
    }
}

pub enum ColorMode {
    Light,
    Dark,
}

impl ThemeColors {
    pub fn current(&self, mode: &ColorMode) -> &ColorPalette {
        match mode {
            ColorMode::Light => &self.light,
            ColorMode::Dark => &self.dark,
        }
    }
}
