//! Plugin sandbox — capability-based security model.
//!
//! Enforces the permissions declared in each plugin's manifest.
//! WASM plugins run in Wasmtime + WASI; Lua plugins have restricted APIs.

use crate::manifest::Permissions;
use std::path::PathBuf;
use tracing::{debug, warn};

/// Security context for a running plugin.
#[derive(Debug, Clone)]
pub struct Sandbox {
    pub permissions: Permissions,
    pub plugin_name: String,
}

impl Sandbox {
    /// Create a new sandbox from permissions.
    pub fn new(plugin_name: impl Into<String>, permissions: Permissions) -> Self {
        Self {
            permissions,
            plugin_name: plugin_name.into(),
        }
    }

    /// Check if filesystem read is allowed for the given path.
    pub fn can_read_file(&self, path: &std::path::Path) -> bool {
        let allowed = self.resolve_path_allowed(path, "read");
        if !allowed {
            warn!(
                "Plugin {} denied read access to {}",
                self.plugin_name,
                path.display()
            );
        }
        allowed
    }

    /// Check if filesystem write is allowed for the given path.
    pub fn can_write_file(&self, _path: &std::path::Path) -> bool {
        // Write access is never granted to plugins by default.
        false
    }

    /// Check if network access is allowed for the given host.
    pub fn can_connect(&self, host: &str) -> bool {
        let allowed = self.permissions.network.iter().any(|allowed| {
            if allowed == "*" {
                true
            } else {
                host.ends_with(allowed)
            }
        });
        if !allowed {
            warn!(
                "Plugin {} denied network access to {}",
                self.plugin_name, host
            );
        }
        allowed
    }

    /// Check if shell execution is allowed.
    pub fn can_exec_shell(&self) -> bool {
        self.permissions.shell_exec
    }

    /// Check if the plugin can inject AI context.
    pub fn can_provide_ai_context(&self) -> bool {
        self.permissions.ai_context
    }

    /// Check if the plugin can render a sidebar panel.
    pub fn can_render_panel(&self) -> bool {
        self.permissions.render_panel
    }

    fn resolve_path_allowed(
        &self,
        path: &std::path::Path,
        op: &str,
    ) -> bool {
        let path_str = path.to_string_lossy();
        for perm in &self.permissions.filesystem {
            let parts: Vec<&str> = perm.splitn(2, ':').collect();
            if parts.len() != 2 {
                continue;
            }
            let (perm_op, pattern) = (parts[0], parts[1]);
            if perm_op != op {
                continue;
            }

            let expanded = expand_path_pattern(pattern);
            if path_str.starts_with(&expanded) {
                return true;
            }
        }
        false
    }
}

/// Expand special path patterns like `$CWD` and `~`.
fn expand_path_pattern(pattern: &str) -> String {
    let mut result = pattern.to_string();
    if result.starts_with("$") {
        if result.starts_with("$CWD") {
            if let Ok(cwd) = std::env::current_dir() {
                result = cwd.to_string_lossy().to_string() + &result[4..];
            }
        }
    } else if result.starts_with("~") {
        if let Some(home) = dirs::home_dir() {
            result = home.to_string_lossy().to_string() + &result[1..];
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_filesystem_read() {
        let perms = Permissions {
            filesystem: vec!["read:/tmp".into()],
            ..Default::default()
        };
        let sandbox = Sandbox::new("test", perms);
        assert!(sandbox.can_read_file(Path::new("/tmp/file.txt")));
        assert!(!sandbox.can_read_file(Path::new("/etc/passwd")));
    }

    #[test]
    fn test_sandbox_network_denied_by_default() {
        let perms = Permissions::default();
        let sandbox = Sandbox::new("test", perms);
        assert!(!sandbox.can_connect("example.com"));
    }

    #[test]
    fn test_sandbox_shell_exec() {
        let perms = Permissions {
            shell_exec: true,
            ..Default::default()
        };
        let sandbox = Sandbox::new("test", perms);
        assert!(sandbox.can_exec_shell());
    }
}
