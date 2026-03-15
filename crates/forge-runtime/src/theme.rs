//! Theme system — parse [theme] from forge.toml, detect OS mode, runtime switching

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

// ─────────────────────────────────────────────────────────────────────────────
// Theme mode
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    /// Follow the OS preference.
    System,
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::System
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Color palette (one set for light, one for dark)
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorPalette {
    pub background: String,
    pub foreground: String,
    pub primary: String,
    pub primary_foreground: String,
    pub secondary: String,
    pub secondary_foreground: String,
    pub muted: String,
    pub muted_foreground: String,
    pub accent: String,
    pub accent_foreground: String,
    pub destructive: String,
    pub destructive_foreground: String,
    pub border: String,
    pub input: String,
    pub ring: String,
    pub card: String,
    pub card_foreground: String,
    pub popover: String,
    pub popover_foreground: String,
    /// Arbitrary user-defined extras.
    #[serde(flatten)]
    pub custom: HashMap<String, String>,
}

impl Default for ColorPalette {
    fn default() -> Self {
        Self {
            background: "#ffffff".into(),
            foreground: "#0a0a0a".into(),
            primary: "#171717".into(),
            primary_foreground: "#fafafa".into(),
            secondary: "#f5f5f5".into(),
            secondary_foreground: "#171717".into(),
            muted: "#f5f5f5".into(),
            muted_foreground: "#737373".into(),
            accent: "#f5f5f5".into(),
            accent_foreground: "#171717".into(),
            destructive: "#ef4444".into(),
            destructive_foreground: "#fafafa".into(),
            border: "#e5e5e5".into(),
            input: "#e5e5e5".into(),
            ring: "#171717".into(),
            card: "#ffffff".into(),
            card_foreground: "#0a0a0a".into(),
            popover: "#ffffff".into(),
            popover_foreground: "#0a0a0a".into(),
            custom: HashMap::new(),
        }
    }
}

impl ColorPalette {
    pub fn dark_default() -> Self {
        Self {
            background: "#0a0a0a".into(),
            foreground: "#fafafa".into(),
            primary: "#fafafa".into(),
            primary_foreground: "#171717".into(),
            secondary: "#262626".into(),
            secondary_foreground: "#fafafa".into(),
            muted: "#262626".into(),
            muted_foreground: "#a3a3a3".into(),
            accent: "#262626".into(),
            accent_foreground: "#fafafa".into(),
            destructive: "#7f1d1d".into(),
            destructive_foreground: "#fafafa".into(),
            border: "#262626".into(),
            input: "#262626".into(),
            ring: "#d4d4d4".into(),
            card: "#0a0a0a".into(),
            card_foreground: "#fafafa".into(),
            popover: "#0a0a0a".into(),
            popover_foreground: "#fafafa".into(),
            custom: HashMap::new(),
        }
    }

    /// Look up a color by CSS-variable-style name, e.g. `"background"` → `"#ffffff"`.
    pub fn get(&self, name: &str) -> Option<&str> {
        match name {
            "background" => Some(&self.background),
            "foreground" => Some(&self.foreground),
            "primary" => Some(&self.primary),
            "primary-foreground" => Some(&self.primary_foreground),
            "secondary" => Some(&self.secondary),
            "secondary-foreground" => Some(&self.secondary_foreground),
            "muted" => Some(&self.muted),
            "muted-foreground" => Some(&self.muted_foreground),
            "accent" => Some(&self.accent),
            "accent-foreground" => Some(&self.accent_foreground),
            "destructive" => Some(&self.destructive),
            "destructive-foreground" => Some(&self.destructive_foreground),
            "border" => Some(&self.border),
            "input" => Some(&self.input),
            "ring" => Some(&self.ring),
            "card" => Some(&self.card),
            "card-foreground" => Some(&self.card_foreground),
            "popover" => Some(&self.popover),
            "popover-foreground" => Some(&self.popover_foreground),
            other => self.custom.get(other).map(|s| s.as_str()),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Theme config  (mirrors [theme] in forge.toml)
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    #[serde(default)]
    pub mode: ThemeMode,
    #[serde(default)]
    pub light: ColorPalette,
    #[serde(default = "ColorPalette::dark_default")]
    pub dark: ColorPalette,
    /// CSS-length radius tokens, e.g. `{ "sm": "4px", "md": "8px" }`.
    #[serde(default)]
    pub radius: HashMap<String, String>,
    /// Font-family overrides, e.g. `{ "sans": "Inter", "mono": "JetBrains Mono" }`.
    #[serde(default)]
    pub fonts: HashMap<String, String>,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        let mut radius = HashMap::new();
        radius.insert("none".into(), "0px".into());
        radius.insert("sm".into(), "2px".into());
        radius.insert("md".into(), "6px".into());
        radius.insert("lg".into(), "8px".into());
        radius.insert("xl".into(), "12px".into());
        radius.insert("2xl".into(), "16px".into());
        radius.insert("full".into(), "9999px".into());

        Self {
            mode: ThemeMode::System,
            light: ColorPalette::default(),
            dark: ColorPalette::dark_default(),
            radius,
            fonts: HashMap::new(),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ThemeManager — runtime state, OS detection, switching
// ─────────────────────────────────────────────────────────────────────────────

pub struct ThemeManager {
    config: ThemeConfig,
    /// The resolved mode after accounting for `System`.
    active_mode: RwLock<ThemeMode>,
    /// Callbacks registered via `on_change`.
    change_listeners: RwLock<Vec<Arc<dyn Fn(ThemeMode) + Send + Sync>>>,
}

impl ThemeManager {
    pub fn new(config: ThemeConfig) -> Self {
        let resolved = Self::resolve_system_mode(&config.mode);
        Self {
            config,
            active_mode: RwLock::new(resolved),
            change_listeners: RwLock::new(Vec::new()),
        }
    }

    /// Detect whether the OS currently prefers dark mode.
    /// Returns `ThemeMode::Dark` or `ThemeMode::Light` (never `System`).
    pub fn detect_os_mode() -> ThemeMode {
        // Use the `dark-light` detection heuristic.
        // On Windows: registry `AppsUseLightTheme == 0` means dark.
        // On macOS / Linux: environment variable or GTK theme name.
        // We use a best-effort approach via env vars and fallback to Light.
        #[cfg(target_os = "windows")]
        {
            // Read HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize
            // AppsUseLightTheme REG_DWORD: 0 = dark, 1 = light.
            // For portability we shell out via the registry API if available.
            // Stub: assume light unless a well-known env override is set.
            if std::env::var("FORGE_DARK_MODE").as_deref() == Ok("1") {
                return ThemeMode::Dark;
            }
            ThemeMode::Light
        }
        #[cfg(target_os = "macos")]
        {
            // `defaults read -g AppleInterfaceStyle` returns "Dark" when dark mode is on.
            if let Ok(output) = std::process::Command::new("defaults")
                .args(["read", "-g", "AppleInterfaceStyle"])
                .output()
            {
                if String::from_utf8_lossy(&output.stdout)
                    .trim()
                    .eq_ignore_ascii_case("dark")
                {
                    return ThemeMode::Dark;
                }
            }
            ThemeMode::Light
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            // Linux: GTK_THEME env or fallback.
            if let Ok(theme) = std::env::var("GTK_THEME") {
                if theme.to_lowercase().contains("dark") {
                    return ThemeMode::Dark;
                }
            }
            if std::env::var("FORGE_DARK_MODE").as_deref() == Ok("1") {
                return ThemeMode::Dark;
            }
            ThemeMode::Light
        }
    }

    fn resolve_system_mode(mode: &ThemeMode) -> ThemeMode {
        match mode {
            ThemeMode::System => Self::detect_os_mode(),
            other => other.clone(),
        }
    }

    /// Current resolved mode (`Light` or `Dark`, never `System`).
    pub fn current_mode(&self) -> ThemeMode {
        self.active_mode.read().unwrap().clone()
    }

    /// Active color palette for the current mode.
    pub fn colors(&self) -> &ColorPalette {
        match self.current_mode() {
            ThemeMode::Dark => &self.config.dark,
            _ => &self.config.light,
        }
    }

    /// Switch theme at runtime. `mode` may be `System` (re-detects OS preference).
    pub fn set_mode(&self, mode: ThemeMode) {
        let resolved = Self::resolve_system_mode(&mode);
        *self.active_mode.write().unwrap() = resolved.clone();
        for cb in self.change_listeners.read().unwrap().iter() {
            cb(resolved.clone());
        }
    }

    /// Register a callback that fires when the theme changes.
    pub fn on_change(&self, cb: impl Fn(ThemeMode) + Send + Sync + 'static) {
        self.change_listeners.write().unwrap().push(Arc::new(cb));
    }

    /// Resolve a CSS-variable-style token: `"bg-background"` → `"#ffffff"`.
    /// Strips the leading category prefix (`bg-`, `text-`, `border-`) before
    /// looking up in the active palette.
    pub fn resolve_color_token(&self, token: &str) -> Option<String> {
        let name = token
            .trim_start_matches("bg-")
            .trim_start_matches("text-")
            .trim_start_matches("border-")
            .trim_start_matches("ring-");
        self.colors().get(name).map(|s| s.to_string())
    }

    /// Resolve a radius token: `"rounded-md"` → `"6px"`.
    pub fn resolve_radius_token(&self, token: &str) -> Option<String> {
        let key = token.trim_start_matches("rounded-");
        self.config.radius.get(key).cloned()
    }

    /// Access the raw config.
    pub fn config(&self) -> &ThemeConfig {
        &self.config
    }
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::new(ThemeConfig::default())
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// forge.toml parser helper
// ─────────────────────────────────────────────────────────────────────────────

/// Parse the `[theme]` block from a forge.toml string.
pub fn parse_theme_config(toml_content: &str) -> Result<ThemeConfig, String> {
    #[derive(Deserialize)]
    struct ForgeToml {
        #[serde(default)]
        theme: ThemeConfig,
    }

    toml::from_str::<ForgeToml>(toml_content)
        .map(|t| t.theme)
        .map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_palette_has_expected_keys() {
        let p = ColorPalette::default();
        assert_eq!(p.background, "#ffffff");
        assert_eq!(p.foreground, "#0a0a0a");
    }

    #[test]
    fn test_dark_palette_differs_from_light() {
        let light = ColorPalette::default();
        let dark = ColorPalette::dark_default();
        assert_ne!(light.background, dark.background);
    }

    #[test]
    fn test_palette_get() {
        let p = ColorPalette::default();
        assert_eq!(p.get("background"), Some("#ffffff"));
        assert_eq!(p.get("nonexistent"), None);
    }

    #[test]
    fn test_theme_manager_resolves_light_colors() {
        let mut config = ThemeConfig::default();
        config.mode = ThemeMode::Light;
        let mgr = ThemeManager::new(config);
        assert_eq!(mgr.colors().background, "#ffffff");
    }

    #[test]
    fn test_theme_manager_resolves_dark_colors() {
        let mut config = ThemeConfig::default();
        config.mode = ThemeMode::Dark;
        let mgr = ThemeManager::new(config);
        assert_eq!(mgr.colors().background, "#0a0a0a");
    }

    #[test]
    fn test_set_mode_switches_palette() {
        let mgr = ThemeManager::default();
        mgr.set_mode(ThemeMode::Dark);
        assert_eq!(mgr.current_mode(), ThemeMode::Dark);
        assert_eq!(mgr.colors().background, "#0a0a0a");

        mgr.set_mode(ThemeMode::Light);
        assert_eq!(mgr.current_mode(), ThemeMode::Light);
        assert_eq!(mgr.colors().background, "#ffffff");
    }

    #[test]
    fn test_on_change_callback() {
        use std::sync::atomic::{AtomicBool, Ordering};

        let mgr = ThemeManager::default();
        let triggered = Arc::new(AtomicBool::new(false));
        let triggered2 = triggered.clone();
        mgr.on_change(move |_mode| {
            triggered2.store(true, Ordering::SeqCst);
        });

        mgr.set_mode(ThemeMode::Dark);
        assert!(triggered.load(Ordering::SeqCst));
    }

    #[test]
    fn test_resolve_color_token() {
        let mut config = ThemeConfig::default();
        config.mode = ThemeMode::Light;
        let mgr = ThemeManager::new(config);

        assert_eq!(
            mgr.resolve_color_token("bg-background"),
            Some("#ffffff".into())
        );
        assert_eq!(
            mgr.resolve_color_token("text-foreground"),
            Some("#0a0a0a".into())
        );
        assert_eq!(
            mgr.resolve_color_token("border-border"),
            Some("#e5e5e5".into())
        );
    }

    #[test]
    fn test_resolve_radius_token() {
        let mgr = ThemeManager::default();
        assert_eq!(mgr.resolve_radius_token("rounded-md"), Some("6px".into()));
        assert_eq!(mgr.resolve_radius_token("rounded-full"), Some("9999px".into()));
    }

    #[test]
    fn test_parse_theme_config_from_toml() {
        let toml = r#"
[theme]
mode = "dark"

[theme.light]
background = "#fefefe"

[theme.dark]
background = "#111111"
"#;
        let config = parse_theme_config(toml).unwrap();
        assert_eq!(config.mode, ThemeMode::Dark);
        assert_eq!(config.light.background, "#fefefe");
        assert_eq!(config.dark.background, "#111111");
    }

    #[test]
    fn test_parse_empty_toml_gives_defaults() {
        let config = parse_theme_config("").unwrap();
        assert_eq!(config.mode, ThemeMode::System);
        assert_eq!(config.light.background, "#ffffff");
    }

    #[test]
    fn test_custom_color_in_palette() {
        let toml = r#"
[theme.light]
background = "#fff"
brand = "#ff6600"
"#;
        let config = parse_theme_config(toml).unwrap();
        assert_eq!(config.light.custom.get("brand").map(|s| s.as_str()), Some("#ff6600"));
        assert_eq!(config.light.get("brand"), Some("#ff6600"));
    }
}
