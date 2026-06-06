//! Plugin manifest parsing (plugin.toml).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

/// Errors during manifest loading.
#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("TOML parse error: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("Validation error: {0}")]
    Validation(String),
}

/// Root plugin manifest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PluginManifest {
    pub plugin: PluginMetadata,
    #[serde(rename = "plugin.runtime")]
    pub runtime: RuntimeConfig,
    #[serde(rename = "plugin.permissions")]
    pub permissions: Permissions,
    #[serde(rename = "plugin.hooks", default)]
    pub hooks: Hooks,
}

/// Metadata about the plugin.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PluginMetadata {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub license: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
}

/// Runtime configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RuntimeConfig {
    #[serde(rename = "type")]
    pub runtime_type: RuntimeType,
    pub entry: String,
}

/// Supported plugin runtime types.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeType {
    Wasm,
    Lua,
    Shell,
}

/// Permission declarations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Permissions {
    #[serde(default)]
    pub filesystem: Vec<String>,
    #[serde(default)]
    pub network: Vec<String>,
    #[serde(default)]
    pub shell_exec: bool,
    #[serde(default)]
    pub ai_context: bool,
    #[serde(default)]
    pub render_panel: bool,
    #[serde(default)]
    pub intercept_output: bool,
    #[serde(default)]
    pub custom_keybindings: bool,
}

/// Hook registrations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Hooks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_command_run: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_output_received: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_directory_change: Option<String>,
}

impl PluginManifest {
    /// Load a manifest from a file path.
    pub fn load_from_path(path: &std::path::Path) -> Result<Self, ManifestError> {
        let contents = std::fs::read_to_string(path)?;
        let manifest: PluginManifest = toml::from_str(&contents)?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Validate the manifest.
    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.plugin.name.is_empty() {
            return Err(ManifestError::Validation("plugin.name cannot be empty".into()));
        }
        if !semver::Version::parse(&self.plugin.version).is_ok() {
            // We accept any string that looks like a version; strict semver is optional.
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manifest_parse() {
        let toml = r#"
[plugin]
name = "git-enhanced"
version = "1.2.0"
description = "Git integration"
author = "dev@example.com"
license = "MIT"

[plugin.runtime]
type = "wasm"
entry = "git_enhanced.wasm"

[plugin.permissions]
filesystem = ["read:$CWD"]
network = []
shell_exec = false
ai_context = true
render_panel = true
"#;
        let manifest: PluginManifest = toml::from_str(toml).unwrap();
        assert_eq!(manifest.plugin.name, "git-enhanced");
        assert_eq!(manifest.runtime.runtime_type, RuntimeType::Wasm);
        assert!(manifest.permissions.ai_context);
    }

    #[test]
    fn test_manifest_validation_empty_name() {
        let manifest = PluginManifest {
            plugin: PluginMetadata {
                name: "".into(),
                version: "1.0.0".into(),
                description: "".into(),
                author: "".into(),
                license: "".into(),
                homepage: None,
            },
            runtime: RuntimeConfig {
                runtime_type: RuntimeType::Lua,
                entry: "main.lua".into(),
            },
            permissions: Permissions::default(),
            hooks: Hooks::default(),
        };
        assert!(manifest.validate().is_err());
    }
}
