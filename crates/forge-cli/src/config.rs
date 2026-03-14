//! Forge configuration schema
//! Defines the structure of forge.toml

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ForgeConfig {
    pub build: BuildConfig,
    pub theme: Option<ThemeConfig>,
    pub database: Option<DatabaseConfig>,
    pub tray: Option<TrayConfig>,
    pub sync: Option<SyncConfig>,
    pub logging: Option<LoggingConfig>,
    pub security: Option<SecurityConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BuildConfig {
    pub name: String,
    pub version: String,
    pub icon: Option<String>,
    pub identifier: Option<String>,
    pub windows: Option<WindowsBuildConfig>,
    pub macos: Option<MacosBuildConfig>,
    pub linux: Option<LinuxBuildConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WindowsBuildConfig {
    pub target: Option<String>,
    pub installer: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MacosBuildConfig {
    pub target: Option<String>,
    pub bundle: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LinuxBuildConfig {
    pub target: Option<String>,
    pub bundle: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ThemeConfig {
    pub radius: Option<String>,
    pub colors: ThemeColors,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ThemeColors {
    pub light: ColorPalette,
    pub dark: ColorPalette,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ColorPalette {
    pub background: String,
    pub foreground: String,
    pub primary: String,
    pub primary_fg: Option<String>,
    pub muted: Option<String>,
    pub muted_fg: Option<String>,
    pub accent: Option<String>,
    pub destructive: Option<String>,
    pub border: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatabaseConfig {
    pub default: DatabaseConnection,
    #[serde(flatten)]
    pub others: std::collections::HashMap<String, DatabaseConnection>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatabaseConnection {
    pub url: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TrayConfig {
    pub icon: String,
    pub tooltip: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SyncConfig {
    pub retry_strategy: Option<String>,
    pub conflict_policy: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LoggingConfig {
    pub level: Option<String>,
    pub format: Option<String>,
    pub output: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SecurityConfig {
    pub content_security_policy: Option<String>,
}

impl Default for ForgeConfig {
    fn default() -> Self {
        Self {
            build: BuildConfig {
                name: "My App".into(),
                version: "0.1.0".into(),
                icon: None,
                identifier: None,
                windows: None,
                macos: None,
                linux: None,
            },
            theme: Some(ThemeConfig {
                radius: Some("0.5rem".into()),
                colors: ThemeColors {
                    light: ColorPalette {
                        background: "#ffffff".into(),
                        foreground: "#0a0a0a".into(),
                        primary: "#18181b".into(),
                        primary_fg: Some("#fafafa".into()),
                        muted: Some("#f4f4f5".into()),
                        muted_fg: Some("#71717a".into()),
                        accent: Some("#f4f4f5".into()),
                        destructive: Some("#ef4444".into()),
                        border: Some("#e4e4e7".into()),
                    },
                    dark: ColorPalette {
                        background: "#09090b".into(),
                        foreground: "#fafafa".into(),
                        primary: "#fafafa".into(),
                        primary_fg: Some("#18181b".into()),
                        muted: Some("#27272a".into()),
                        muted_fg: Some("#a1a1aa".into()),
                        accent: Some("#27272a".into()),
                        destructive: Some("#7f1d1d".into()),
                        border: Some("#27272a".into()),
                    },
                },
            }),
            database: None,
            tray: None,
            sync: None,
            logging: None,
            security: None,
        }
    }
}

pub fn load_config(path: &str) -> Result<ForgeConfig, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    let config: ForgeConfig = toml::from_str(&content)?;
    Ok(config)
}
