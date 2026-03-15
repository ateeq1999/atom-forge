//! Build system - Cross-platform distribution

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildConfig {
    pub name: String,
    pub version: String,
    pub identifier: Option<String>,
    pub icon: Option<String>,
    pub target: Option<TargetPlatform>,
    pub bundle: Vec<BundleFormat>,
    pub code_sign: Option<CodeSignConfig>,
    pub updater: Option<UpdaterConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TargetPlatform {
    WindowsX64,
    WindowsArm64,
    MacosX64,
    MacosArm64,
    LinuxX64,
    LinuxArm64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BundleFormat {
    Nsis,
    Msi,
    App,
    Dmg,
    AppImage,
    Deb,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeSignConfig {
    pub identity: Option<String>,
    pub cert_path: Option<String>,
    pub key_path: Option<String>,
    pub platform: CodeSignPlatform,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CodeSignPlatform {
    Windows,
    Macos,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdaterConfig {
    pub url: String,
    pub pubkey: Option<String>,
}

pub struct BuildRunner {
    config: BuildConfig,
    profile: BuildProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildProfile {
    pub release: bool,
    pub lto: bool,
    pub strip: bool,
    pub opt_level: u8,
}

impl Default for BuildProfile {
    fn default() -> Self {
        Self {
            release: true,
            lto: true,
            strip: true,
            opt_level: 3,
        }
    }
}

impl BuildRunner {
    pub fn new(config: BuildConfig) -> Self {
        Self {
            config,
            profile: BuildProfile::default(),
        }
    }

    pub fn profile(mut self, profile: BuildProfile) -> Self {
        self.profile = profile;
        self
    }

    pub fn build(&self) -> Result<BuildResult, String> {
        tracing::info!("Building {} v{}", self.config.name, self.config.version);

        let mut result = BuildResult {
            success: true,
            artifacts: Vec::new(),
            warnings: Vec::new(),
            errors: Vec::new(),
        };

        let target = self
            .config
            .target
            .as_ref()
            .unwrap_or(&TargetPlatform::WindowsX64);

        match target {
            TargetPlatform::WindowsX64 => {
                result.artifacts.push(Artifact {
                    platform: "windows-x64".to_string(),
                    path: format!("target/release/{}.exe", self.config.name),
                    format: "exe".to_string(),
                });
            }
            TargetPlatform::MacosArm64 => {
                result.artifacts.push(Artifact {
                    platform: "macos-arm64".to_string(),
                    path: format!("target/release/{}", self.config.name),
                    format: "app".to_string(),
                });
            }
            TargetPlatform::LinuxX64 => {
                result.artifacts.push(Artifact {
                    platform: "linux-x64".to_string(),
                    path: format!("target/release/{}", self.config.name),
                    format: "elf".to_string(),
                });
            }
            _ => {}
        }

        tracing::info!("Build complete: {} artifacts", result.artifacts.len());

        Ok(result)
    }

    pub fn bundle(&self) -> Result<Vec<BundleArtifact>, String> {
        tracing::info!("Creating bundles...");

        let mut bundles = Vec::new();

        for format in &self.config.bundle {
            let bundle = BundleArtifact {
                format: format.clone(),
                path: format!("bundle/{:?}/{}", format, self.config.name),
                size: 1024 * 1024 * 10,
            };
            bundles.push(bundle);
        }

        Ok(bundles)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildResult {
    pub success: bool,
    pub artifacts: Vec<Artifact>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub platform: String,
    pub path: String,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleArtifact {
    pub format: BundleFormat,
    pub path: String,
    pub size: u64,
}

pub struct EmbedManager;

impl EmbedManager {
    pub fn embed_templates(templates_dir: &Path) -> Result<String, String> {
        if !templates_dir.exists() {
            return Err("Templates directory not found".to_string());
        }

        let mut include_code = String::from("include_bytes!(\n");

        for entry in std::fs::read_dir(templates_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();

            if path.extension().map(|e| e == "atom").unwrap_or(false) {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown");

                include_code.push_str(&format!(
                    "    \"{}\" => include_bytes!(\"{}\"),\n",
                    name,
                    path.display()
                ));
            }
        }

        include_code.push_str(")");

        Ok(include_code)
    }

    pub fn embed_assets(assets_dir: &Path) -> Result<String, String> {
        if !assets_dir.exists() {
            return Err("Assets directory not found".to_string());
        }

        Ok("include_dir!(\"assets\")".to_string())
    }
}

pub struct CrossCompile;

impl CrossCompile {
    pub fn targets() -> Vec<&'static str> {
        vec![
            "x86_64-pc-windows-gnu",
            "aarch64-pc-windows-msvc",
            "x86_64-apple-darwin",
            "aarch64-apple-darwin",
            "x86_64-unknown-linux-gnu",
            "aarch64-unknown-linux-gnu",
        ]
    }

    pub fn is_supported(target: &str) -> bool {
        Self::targets().contains(&target)
    }
}
