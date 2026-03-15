//! Forge configuration schema
//! Defines the structure of forge.toml

use serde::{Deserialize, Serialize};

/// Top-level `forge.toml` configuration.
///
/// The `[app]` section replaces the old `[package]` naming (which collided
/// with Cargo's own `[package]` table in mental model).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ForgeConfig {
    /// `[app]` — application identity and bundle metadata.
    pub app: AppConfig,
    /// `[build]` — per-platform build and distribution settings.
    #[serde(default)]
    pub build: BuildConfig,
    /// `[window]` — default window appearance and dimensions.
    pub window: Option<WindowConfig>,
    /// `[theme]` — design token overrides.
    pub theme: Option<ThemeConfig>,
    /// `[database]` — database connection strings.
    pub database: Option<DatabaseConfig>,
    /// `[tray]` — system tray icon and menu.
    pub tray: Option<TrayConfig>,
    /// `[sync]` — offline mutation queue and conflict resolution.
    pub sync: Option<SyncConfig>,
    /// `[logging]` — structured log level, format, and output.
    pub logging: Option<LoggingConfig>,
    /// `[security]` — template sandbox and CSP-equivalent settings.
    pub security: Option<SecurityConfig>,
    /// `[update]` — auto-update check configuration.
    pub update: Option<UpdateConfig>,
}

/// `[app]` — application identity shown in OS title bars and app stores.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AppConfig {
    /// Human-readable application name (e.g. "My App").
    pub name: String,
    /// Semantic version string (e.g. "1.0.0").
    pub version: String,
    /// Reverse-DNS bundle identifier (e.g. "com.example.myapp").
    pub id: Option<String>,
    /// Path to the application icon (e.g. "assets/icon.png").
    pub icon: Option<String>,
}

/// `[build]` — per-platform distribution settings.
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct BuildConfig {
    pub windows: Option<WindowsBuildConfig>,
    pub macos: Option<MacosBuildConfig>,
    pub linux: Option<LinuxBuildConfig>,
}

/// `[window]` — default window dimensions and chrome settings.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WindowConfig {
    pub title: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub min_width: Option<u32>,
    pub min_height: Option<u32>,
    pub resizable: Option<bool>,
    pub decorations: Option<bool>,
    pub transparent: Option<bool>,
    pub always_on_top: Option<bool>,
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
    /// `"exponential"` | `"linear"` | `"none"` (default: `"exponential"`)
    pub retry_strategy: Option<String>,
    pub max_retries: Option<u32>,
    /// `"last-write-wins"` | `"first-write-wins"` | `"manual"`
    pub conflict_policy: Option<String>,
}

/// `[update]` — automatic update check settings.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UpdateConfig {
    /// URL of the update manifest (e.g. `"https://releases.myapp.com"`).
    pub url: String,
    pub auto_check: Option<bool>,
    /// Polling interval as a duration string (e.g. `"24h"`, `"30m"`).
    pub interval: Option<String>,
}

/// `[logging]` — structured logging settings.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LoggingConfig {
    /// `"trace"` | `"debug"` | `"info"` | `"warn"` | `"error"` (default: `"info"`)
    pub level: Option<String>,
    /// `"pretty"` (dev) | `"json"` (production)
    pub format: Option<String>,
    /// `"stderr"` | `"file"` (default: `"stderr"`)
    pub output: Option<String>,
    /// Log file path — used when `output = "file"`.
    pub file: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SecurityConfig {
    pub content_security_policy: Option<String>,
}

impl Default for ForgeConfig {
    fn default() -> Self {
        Self {
            app: AppConfig {
                name: "My App".into(),
                version: "0.1.0".into(),
                id: None,
                icon: None,
            },
            build: BuildConfig::default(),
            window: Some(WindowConfig {
                title: None,
                width: Some(1280),
                height: Some(800),
                min_width: Some(800),
                min_height: Some(600),
                resizable: Some(true),
                decorations: Some(true),
                transparent: Some(false),
                always_on_top: Some(false),
            }),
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
            logging: Some(LoggingConfig {
                level: Some("info".into()),
                format: Some("pretty".into()),
                output: Some("stderr".into()),
                file: None,
            }),
            security: None,
            update: None,
        }
    }
}

pub fn load_config(path: &str) -> Result<ForgeConfig, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    let config: ForgeConfig = toml::from_str(&content)?;
    Ok(config)
}
