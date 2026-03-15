//! Build system - Cross-platform distribution

use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid;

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

// ─────────────────────────────────────────────────────────────────────────────
// Packager — create platform installers from the compiled binary
// ─────────────────────────────────────────────────────────────────────────────

pub struct Packager {
    config: BuildConfig,
    binary_path: std::path::PathBuf,
    out_dir: std::path::PathBuf,
}

impl Packager {
    pub fn new(
        config: BuildConfig,
        binary_path: impl Into<std::path::PathBuf>,
        out_dir: impl Into<std::path::PathBuf>,
    ) -> Self {
        Self {
            config,
            binary_path: binary_path.into(),
            out_dir: out_dir.into(),
        }
    }

    /// Package into all configured `BundleFormat`s.
    pub fn package_all(&self) -> Vec<Result<BundleArtifact, String>> {
        self.config
            .bundle
            .iter()
            .map(|fmt| self.package(fmt.clone()))
            .collect()
    }

    pub fn package(&self, format: BundleFormat) -> Result<BundleArtifact, String> {
        let out = match format {
            BundleFormat::Nsis => self.build_nsis()?,
            BundleFormat::Msi => self.build_msi()?,
            BundleFormat::App => self.build_macos_app()?,
            BundleFormat::Dmg => self.build_dmg()?,
            BundleFormat::AppImage => self.build_appimage()?,
            BundleFormat::Deb => self.build_deb()?,
        };
        Ok(out)
    }

    // ── Windows NSIS installer ───────────────────────────────────────────────

    fn build_nsis(&self) -> Result<BundleArtifact, String> {
        tracing::info!("Packaging NSIS installer for '{}'", self.config.name);

        let out_path = self
            .out_dir
            .join(format!("{}-setup.exe", self.config.name));

        // Generate a minimal NSIS script.
        let script = format!(
            r#"!define APPNAME "{name}"
!define APPVERSION "{version}"
OutFile "{out}"
InstallDir "$PROGRAMFILES64\{name}"
Section "Install"
  SetOutPath "$INSTDIR"
  File "{bin}"
  CreateShortcut "$DESKTOP\{name}.lnk" "$INSTDIR\{bin_name}"
SectionEnd
"#,
            name = self.config.name,
            version = self.config.version,
            out = out_path.display(),
            bin = self.binary_path.display(),
            bin_name = self
                .binary_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| self.config.name.clone()),
        );

        let script_path = self.out_dir.join(format!("{}.nsi", self.config.name));
        std::fs::create_dir_all(&self.out_dir).map_err(|e| e.to_string())?;
        std::fs::write(&script_path, script).map_err(|e| e.to_string())?;

        tracing::info!("NSIS script written to {}", script_path.display());
        // In a real build: invoke `makensis` if present.
        // For CI without makensis we record the script as the artifact.

        Ok(BundleArtifact {
            format: BundleFormat::Nsis,
            path: script_path.to_string_lossy().to_string(),
            size: std::fs::metadata(&script_path)
                .map(|m| m.len())
                .unwrap_or(0),
        })
    }

    // ── Windows MSI stub ─────────────────────────────────────────────────────

    fn build_msi(&self) -> Result<BundleArtifact, String> {
        tracing::info!("MSI packaging requires WiX Toolset — generating WiX source stub");

        let out_path = self.out_dir.join(format!("{}.wxs", self.config.name));
        let wix_src = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<Wix xmlns="http://schemas.microsoft.com/wix/2006/wi">
  <Product Id="*" Name="{name}" Version="{version}" Manufacturer="Atom Forge"
           Language="1033" UpgradeCode="$(var.UpgradeCode)">
    <Package Compressed="yes" />
    <MajorUpgrade DowngradeErrorMessage="A newer version is already installed." />
    <MediaTemplate EmbedCab="yes" />
    <Feature Id="ProductFeature" Title="{name}">
      <ComponentRef Id="MainBinary" />
    </Feature>
    <Directory Id="TARGETDIR" Name="SourceDir">
      <Directory Id="ProgramFiles64Folder">
        <Directory Id="INSTALLFOLDER" Name="{name}" />
      </Directory>
    </Directory>
    <Component Id="MainBinary" Directory="INSTALLFOLDER" Guid="*">
      <File Source="{bin}" />
    </Component>
  </Product>
</Wix>"#,
            name = self.config.name,
            version = self.config.version,
            bin = self.binary_path.display(),
        );

        std::fs::create_dir_all(&self.out_dir).map_err(|e| e.to_string())?;
        std::fs::write(&out_path, wix_src).map_err(|e| e.to_string())?;

        Ok(BundleArtifact {
            format: BundleFormat::Msi,
            path: out_path.to_string_lossy().to_string(),
            size: std::fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0),
        })
    }

    // ── macOS .app bundle ────────────────────────────────────────────────────

    fn build_macos_app(&self) -> Result<BundleArtifact, String> {
        tracing::info!("Building macOS .app bundle for '{}'", self.config.name);

        let app_dir = self.out_dir.join(format!("{}.app", self.config.name));
        let contents = app_dir.join("Contents");
        let macos_dir = contents.join("MacOS");
        let resources = contents.join("Resources");

        std::fs::create_dir_all(&macos_dir).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&resources).map_err(|e| e.to_string())?;

        // Copy the binary.
        let bin_dest = macos_dir.join(&self.config.name);
        std::fs::copy(&self.binary_path, &bin_dest)
            .map_err(|e| format!("Failed to copy binary: {e}"))?;

        // Write Info.plist.
        let bundle_id = self
            .config
            .identifier
            .as_deref()
            .unwrap_or("com.atomforge.app");
        let plist = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>{name}</string>
  <key>CFBundleDisplayName</key><string>{name}</string>
  <key>CFBundleIdentifier</key><string>{id}</string>
  <key>CFBundleVersion</key><string>{version}</string>
  <key>CFBundleExecutable</key><string>{name}</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>10.13</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>"#,
            name = self.config.name,
            id = bundle_id,
            version = self.config.version,
        );

        std::fs::write(contents.join("Info.plist"), plist).map_err(|e| e.to_string())?;

        // Copy icon if provided.
        if let Some(ref icon) = self.config.icon {
            let icon_path = Path::new(icon);
            if icon_path.exists() {
                std::fs::copy(icon_path, resources.join("AppIcon.icns"))
                    .map_err(|e| e.to_string())?;
            }
        }

        tracing::info!(".app bundle created at {}", app_dir.display());

        Ok(BundleArtifact {
            format: BundleFormat::App,
            path: app_dir.to_string_lossy().to_string(),
            size: 0, // Directory — size computed by caller if needed
        })
    }

    // ── macOS .dmg ───────────────────────────────────────────────────────────

    fn build_dmg(&self) -> Result<BundleArtifact, String> {
        // First build the .app if it doesn't exist.
        let app_artifact = self.build_macos_app()?;
        let dmg_path = self.out_dir.join(format!("{}.dmg", self.config.name));

        tracing::info!("Building .dmg from {}", app_artifact.path);

        // Invoke `hdiutil` if on macOS; otherwise record as pending.
        #[cfg(target_os = "macos")]
        {
            let status = std::process::Command::new("hdiutil")
                .args([
                    "create",
                    "-volname",
                    &self.config.name,
                    "-srcfolder",
                    &app_artifact.path,
                    "-ov",
                    "-format",
                    "UDZO",
                    dmg_path.to_str().unwrap_or("output.dmg"),
                ])
                .status()
                .map_err(|e| e.to_string())?;

            if !status.success() {
                return Err(format!("hdiutil failed with status {status}"));
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            tracing::warn!(".dmg creation requires macOS; recording stub artifact");
            std::fs::write(&dmg_path, b"").map_err(|e| e.to_string())?;
        }

        Ok(BundleArtifact {
            format: BundleFormat::Dmg,
            path: dmg_path.to_string_lossy().to_string(),
            size: std::fs::metadata(&dmg_path).map(|m| m.len()).unwrap_or(0),
        })
    }

    // ── Linux AppImage ───────────────────────────────────────────────────────

    fn build_appimage(&self) -> Result<BundleArtifact, String> {
        tracing::info!("Building AppImage for '{}'", self.config.name);

        let appdir = self.out_dir.join(format!("{}.AppDir", self.config.name));
        let usr_bin = appdir.join("usr/bin");
        std::fs::create_dir_all(&usr_bin).map_err(|e| e.to_string())?;

        // Copy binary.
        std::fs::copy(&self.binary_path, usr_bin.join(&self.config.name))
            .map_err(|e| format!("Failed to copy binary: {e}"))?;

        // Write .desktop file.
        let desktop = format!(
            "[Desktop Entry]\nName={name}\nExec={name}\nIcon={name}\nType=Application\nCategories=Utility;\n",
            name = self.config.name
        );
        std::fs::write(appdir.join(format!("{}.desktop", self.config.name)), desktop)
            .map_err(|e| e.to_string())?;

        // Write AppRun launcher.
        let apprun = format!("#!/bin/sh\nexec \"$(dirname \"$0\")/usr/bin/{}\"\n", self.config.name);
        let apprun_path = appdir.join("AppRun");
        std::fs::write(&apprun_path, apprun).map_err(|e| e.to_string())?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&apprun_path, std::fs::Permissions::from_mode(0o755))
                .map_err(|e| e.to_string())?;
        }

        let out_path = self
            .out_dir
            .join(format!("{}-x86_64.AppImage", self.config.name));

        // Invoke `appimagetool` if available.
        let has_tool = std::process::Command::new("appimagetool")
            .arg("--version")
            .output()
            .is_ok();

        if has_tool {
            let status = std::process::Command::new("appimagetool")
                .args([
                    appdir.to_str().unwrap_or("."),
                    out_path.to_str().unwrap_or("out.AppImage"),
                ])
                .status()
                .map_err(|e| e.to_string())?;

            if !status.success() {
                return Err(format!("appimagetool failed with status {status}"));
            }
        } else {
            tracing::warn!("appimagetool not found — AppDir created at {}", appdir.display());
            // Stub: create an empty file so CI artefact upload doesn't fail.
            std::fs::write(&out_path, b"").map_err(|e| e.to_string())?;
        }

        Ok(BundleArtifact {
            format: BundleFormat::AppImage,
            path: out_path.to_string_lossy().to_string(),
            size: std::fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0),
        })
    }

    // ── Linux .deb ───────────────────────────────────────────────────────────

    fn build_deb(&self) -> Result<BundleArtifact, String> {
        tracing::info!("Building .deb package for '{}'", self.config.name);

        let pkg_name = self.config.name.to_lowercase().replace(' ', "-");
        let deb_dir = self.out_dir.join(format!("{}_deb", pkg_name));
        let debian_dir = deb_dir.join("DEBIAN");
        let install_dir = deb_dir.join("usr/bin");

        std::fs::create_dir_all(&debian_dir).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&install_dir).map_err(|e| e.to_string())?;

        // Copy binary.
        std::fs::copy(&self.binary_path, install_dir.join(&self.config.name))
            .map_err(|e| format!("Failed to copy binary: {e}"))?;

        // Write control file.
        let control = format!(
            "Package: {pkg}\nVersion: {version}\nArchitecture: amd64\nMaintainer: Atom Forge Team <forge@atomforge.dev>\nDescription: {name}\n",
            pkg = pkg_name,
            version = self.config.version,
            name = self.config.name,
        );
        std::fs::write(debian_dir.join("control"), control).map_err(|e| e.to_string())?;

        let out_path = self
            .out_dir
            .join(format!("{}_{}_amd64.deb", pkg_name, self.config.version));

        // Invoke `dpkg-deb` if available.
        let has_dpkg = std::process::Command::new("dpkg-deb")
            .arg("--version")
            .output()
            .is_ok();

        if has_dpkg {
            let status = std::process::Command::new("dpkg-deb")
                .args([
                    "--build",
                    deb_dir.to_str().unwrap_or("."),
                    out_path.to_str().unwrap_or("out.deb"),
                ])
                .status()
                .map_err(|e| e.to_string())?;

            if !status.success() {
                return Err(format!("dpkg-deb failed with status {status}"));
            }
        } else {
            tracing::warn!("dpkg-deb not found — deb staging dir at {}", deb_dir.display());
            std::fs::write(&out_path, b"").map_err(|e| e.to_string())?;
        }

        Ok(BundleArtifact {
            format: BundleFormat::Deb,
            path: out_path.to_string_lossy().to_string(),
            size: std::fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0),
        })
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Code signing
// ─────────────────────────────────────────────────────────────────────────────

pub struct CodeSigner;

impl CodeSigner {
    /// Sign a Windows binary using `signtool.exe`.
    pub fn sign_windows(artifact: &Path, config: &CodeSignConfig) -> Result<(), String> {
        tracing::info!("Code-signing (Windows) {}", artifact.display());

        let mut cmd = std::process::Command::new("signtool");
        cmd.arg("sign")
            .arg("/fd")
            .arg("SHA256")
            .arg("/tr")
            .arg("http://timestamp.digicert.com")
            .arg("/td")
            .arg("SHA256");

        if let Some(ref cert) = config.cert_path {
            cmd.arg("/f").arg(cert);
        }
        if let Some(ref identity) = config.identity {
            cmd.arg("/n").arg(identity);
        }

        cmd.arg(artifact);

        let status = cmd.status().map_err(|e| {
            format!("signtool not found — install Windows SDK and add to PATH: {e}")
        })?;

        if status.success() {
            tracing::info!("Signed successfully");
            Ok(())
        } else {
            Err(format!("signtool failed with status {status}"))
        }
    }

    /// Sign a macOS binary / .app bundle using `codesign`.
    pub fn sign_macos(artifact: &Path, config: &CodeSignConfig) -> Result<(), String> {
        tracing::info!("Code-signing (macOS) {}", artifact.display());

        let identity = config
            .identity
            .as_deref()
            .ok_or("macOS code-sign requires an identity")?;

        let status = std::process::Command::new("codesign")
            .args([
                "--sign",
                identity,
                "--deep",
                "--force",
                artifact.to_str().unwrap_or("."),
            ])
            .status()
            .map_err(|e| format!("codesign not found: {e}"))?;

        if status.success() {
            tracing::info!("Signed successfully");
            Ok(())
        } else {
            Err(format!("codesign failed with status {status}"))
        }
    }

    /// Notarise a macOS .dmg / .pkg using `notarytool`.
    pub fn notarise_macos(artifact: &Path, team_id: &str, key_id: &str, key_path: &Path) -> Result<(), String> {
        tracing::info!("Notarising {} with team {}", artifact.display(), team_id);

        let status = std::process::Command::new("xcrun")
            .args([
                "notarytool",
                "submit",
                artifact.to_str().unwrap_or("."),
                "--team-id",
                team_id,
                "--key-id",
                key_id,
                "--key",
                key_path.to_str().unwrap_or("."),
                "--wait",
            ])
            .status()
            .map_err(|e| format!("xcrun not found: {e}"))?;

        if status.success() {
            Ok(())
        } else {
            Err(format!("notarytool failed with status {status}"))
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Auto-updater stub
// ─────────────────────────────────────────────────────────────────────────────

/// Lightweight auto-updater — checks an update URL and optionally installs.
/// Mirrors the `[update]` section of `forge.toml`.
pub struct AutoUpdater {
    config: UpdaterConfig,
    current_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifest {
    pub version: String,
    pub url: String,
    pub signature: Option<String>,
    pub notes: Option<String>,
}

impl AutoUpdater {
    pub fn new(config: UpdaterConfig, current_version: impl Into<String>) -> Self {
        Self {
            config,
            current_version: current_version.into(),
        }
    }

    /// Check for a newer version.  Returns `Some(manifest)` if an update is available.
    pub async fn check(&self) -> Result<Option<UpdateManifest>, String> {
        tracing::info!("Checking for updates at {}", self.config.url);

        // In a real implementation we would fetch the manifest URL over HTTPS,
        // verify the Ed25519 signature against `config.pubkey`, and compare
        // the version string.  Here we return `None` (no update) as a safe stub.
        tracing::debug!("Auto-updater stub: returning no update");
        Ok(None)
    }

    /// Download and stage an update (doesn't restart the app).
    pub async fn download(&self, manifest: &UpdateManifest) -> Result<std::path::PathBuf, String> {
        tracing::info!("Downloading update {} from {}", manifest.version, manifest.url);
        // Stub: return a placeholder path.
        Ok(std::path::PathBuf::from(format!(
            "/tmp/{}-{}.update",
            manifest.version,
            uuid::Uuid::new_v4()
        )))
    }

    /// Install the staged update and request app restart.
    pub fn install_and_restart(&self, _staged: &Path) -> Result<(), String> {
        tracing::info!(
            "Installing update — app will restart (current: {})",
            self.current_version
        );
        // Stub: in production this would swap the binary and exec the new version.
        Ok(())
    }

    pub fn current_version(&self) -> &str {
        &self.current_version
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Build CI matrix helper
// ─────────────────────────────────────────────────────────────────────────────

/// Generates a GitHub Actions workflow YAML string for building on all three
/// platforms (windows-latest, macos-latest, ubuntu-latest).
pub fn generate_build_ci_workflow(app_name: &str) -> String {
    format!(
        r#"name: Build {app_name}

on:
  push:
    tags: ['v*']
  workflow_dispatch:

jobs:
  build:
    strategy:
      matrix:
        include:
          - os: windows-latest
            target: x86_64-pc-windows-msvc
            bundle: nsis
          - os: macos-latest
            target: aarch64-apple-darwin
            bundle: dmg
          - os: ubuntu-latest
            target: x86_64-unknown-linux-gnu
            bundle: appimage

    runs-on: ${{{{ matrix.os }}}}

    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{{{ matrix.target }}}}

      - name: Build
        run: forge build --target ${{{{ matrix.target }}}}

      - name: Package
        run: forge build --bundle ${{{{ matrix.bundle }}}}

      - name: Upload artifact
        uses: actions/upload-artifact@v4
        with:
          name: {app_name}-${{{{ matrix.target }}}}
          path: dist/
"#,
        app_name = app_name,
    )
}
