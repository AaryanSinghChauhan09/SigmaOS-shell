//! Dynamic module discovery for the shell.
//!
//! Scans a modules directory (`~/.config/sigmaos/modules/*.toml`) for
//! declarative module manifests and materializes them as
//! [`ShellModule`]s. This is the shell-side half of dynamically
//! loadable modules: drop a TOML file in the directory and the shell
//! picks it up on next start/reload — no recompilation.

#![forbid(unsafe_code)]

use crate::sigmaquickshell::{ModuleType, ShellModule};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

/// On-disk module manifest (`*.toml` inside the modules dir).
#[derive(Debug, Deserialize)]
pub struct ModuleManifest {
    pub id: String,
    pub name: String,
    /// "prompt" | "alias" | "function" | "variable" | "plugin" | other.
    #[serde(default = "default_type")]
    pub kind: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub priority: u32,
    /// Inline module content; may also point at `content_file`.
    #[serde(default)]
    pub content: String,
    /// Path (relative to the manifest dir) to a content file.
    #[serde(default)]
    pub content_file: Option<String>,
}

fn default_type() -> String {
    "plugin".into()
}
fn default_true() -> bool {
    true
}

/// Errors from module discovery.
#[derive(Debug, thiserror::Error)]
pub enum ModuleError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("toml error in {0}: {1}")]
    Toml(PathBuf, String),
    #[error("invalid manifest: {0}")]
    Invalid(String),
}

/// Default modules directory under XDG config.
pub fn default_modules_dir() -> PathBuf {
    directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
        .map(|d| d.config_dir().join("modules"))
        .unwrap_or_else(|| PathBuf::from(".config/sigmaos/modules"))
}

/// Parse one manifest file into a [`ShellModule`].
pub fn load_manifest(path: &Path) -> Result<ShellModule, ModuleError> {
    let text = fs::read_to_string(path)?;
    let m: ModuleManifest =
        toml::from_str(&text).map_err(|e| ModuleError::Toml(path.to_path_buf(), e.to_string()))?;
    if m.id.trim().is_empty() || m.name.trim().is_empty() {
        return Err(ModuleError::Invalid(format!(
            "{}: id and name are required",
            path.display()
        )));
    }
    let content = if !m.content.is_empty() {
        m.content
    } else if let Some(rel) = &m.content_file {
        let p = path.parent().unwrap_or_else(|| Path::new(".")).join(rel);
        fs::read_to_string(&p).map_err(|e| {
            ModuleError::Invalid(format!(
                "{}: cannot read content file {}: {e}",
                path.display(),
                p.display()
            ))
        })?
    } else {
        String::new()
    };
    let module_type = match m.kind.as_str() {
        "prompt" => ModuleType::Prompt,
        "alias" => ModuleType::Alias,
        "function" => ModuleType::Function,
        "variable" => ModuleType::Variable,
        "plugin" => ModuleType::Plugin,
        _ => ModuleType::Unknown,
    };
    let mut module = ShellModule::new(m.id, m.name, module_type, content);
    module.enabled = m.enabled;
    module.set_priority(m.priority);
    Ok(module)
}

/// Discover and load all `*.toml` manifests in `dir`, sorted by
/// filename for deterministic order. Missing directory yields an
/// empty list (fresh installs have no modules yet).
pub fn discover(dir: &Path) -> Result<Vec<ShellModule>, ModuleError> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    paths.sort();
    let mut modules = Vec::new();
    for p in paths {
        modules.push(load_manifest(&p)?);
    }
    Ok(modules)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sigmaos-modules-{tag}"));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn load_manifest_parses_fields() {
        // Arrange
        let dir = tmp_dir("parse");
        let path = dir.join("weather.toml");
        fs::write(
            &path,
            r#"
id = "weather"
name = "Weather Widget"
kind = "plugin"
enabled = true
priority = 10
content = "label = \"sunny\""
"#,
        )
        .unwrap();
        // Act
        let m = load_manifest(&path).unwrap();
        // Assert
        assert_eq!(m.module_id, "weather");
        assert_eq!(m.name, "Weather Widget");
        assert!(matches!(m.module_type, ModuleType::Plugin));
        assert!(m.is_enabled());
        assert_eq!(m.priority, 10);
        assert!(m.content.contains("sunny"));
    }

    #[test]
    fn load_manifest_reads_content_file() {
        // Arrange
        let dir = tmp_dir("contentfile");
        fs::write(dir.join("body.qs"), "import Quickshell").unwrap();
        let path = dir.join("mod.toml");
        fs::write(
            &path,
            r#"
id = "m"
name = "M"
content_file = "body.qs"
"#,
        )
        .unwrap();
        // Act
        let m = load_manifest(&path).unwrap();
        // Assert
        assert_eq!(m.content, "import Quickshell");
        // default kind is plugin
        assert!(matches!(m.module_type, ModuleType::Plugin));
    }

    #[test]
    fn load_manifest_rejects_missing_fields() {
        // Arrange
        let dir = tmp_dir("bad");
        let path = dir.join("bad.toml");
        fs::write(&path, "name = \"only name\"\n").unwrap();
        // Act & Assert
        assert!(load_manifest(&path).is_err());
    }

    #[test]
    fn load_manifest_rejects_invalid_toml() {
        // Arrange
        let dir = tmp_dir("invalid");
        let path = dir.join("bad.toml");
        fs::write(&path, "this is [not toml\n").unwrap();
        // Act & Assert
        assert!(matches!(load_manifest(&path), Err(ModuleError::Toml(_, _))));
    }

    #[test]
    fn discover_loads_sorted_and_skips_non_toml() {
        // Arrange
        let dir = tmp_dir("discover");
        fs::write(dir.join("b.toml"), "id=\"b\"\nname=\"B\"\n").unwrap();
        fs::write(dir.join("a.toml"), "id=\"a\"\nname=\"A\"\n").unwrap();
        fs::write(dir.join("ignore.txt"), "id=\"x\"\nname=\"X\"\n").unwrap();
        // Act
        let modules = discover(&dir).unwrap();
        // Assert
        assert_eq!(modules.len(), 2);
        assert_eq!(modules[0].module_id, "a");
        assert_eq!(modules[1].module_id, "b");
    }

    #[test]
    fn discover_missing_dir_is_empty() {
        // Arrange
        let dir = std::env::temp_dir().join("sigmaos-modules-nonexistent-xyz");
        let _ = fs::remove_dir_all(&dir);
        // Act & Assert
        assert!(discover(&dir).unwrap().is_empty());
    }

    #[test]
    fn discover_disabled_module_flag() {
        // Arrange
        let dir = tmp_dir("disabled");
        fs::write(
            dir.join("off.toml"),
            "id=\"off\"\nname=\"Off\"\nenabled=false\n",
        )
        .unwrap();
        // Act
        let modules = discover(&dir).unwrap();
        // Assert
        assert!(!modules[0].is_enabled());
    }

    #[test]
    fn kind_mapping_covers_all_types() {
        // Arrange & Act & Assert via direct parse helper
        for (kind, expect_prompt) in [
            ("prompt", true),
            ("alias", false),
            ("function", false),
            ("variable", false),
            ("plugin", false),
            ("mystery", false),
        ] {
            let dir = tmp_dir(&format!("kind-{kind}"));
            let path = dir.join("m.toml");
            fs::write(&path, format!("id=\"m\"\nname=\"M\"\nkind=\"{kind}\"\n")).unwrap();
            let m = load_manifest(&path).unwrap();
            assert_eq!(
                matches!(m.module_type, ModuleType::Prompt),
                expect_prompt,
                "kind={kind}"
            );
        }
    }
}
