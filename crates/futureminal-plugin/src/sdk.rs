//! Plugin SDK — Rust API for writing Futureminal plugins.
//!
//! This module defines the types and traits that plugin authors use.
//! The actual plugin runtime (WASM/Lua) bridges these types to the host.

use serde::{Deserialize, Serialize};

/// Context provided when a hook fires.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandContext {
    pub command: String,
    pub working_dir: String,
    pub session_id: String,
    pub env: std::collections::HashMap<String, String>,
}

/// Context for rendering a sidebar panel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelContext {
    pub session_id: String,
    pub working_dir: String,
    pub width: u32,
    pub height: u32,
}

/// Result of a hook execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HookResult {
    Continue,
    Suppress,
}

/// A rendered sidebar panel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Panel {
    pub title: String,
    pub content: String, // Markdown / HTML fragment
    pub width: PanelWidth,
}

/// Panel width policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PanelWidth {
    Fixed(u16),
    Percentage(u8),
    Auto,
}

/// Suggested command replacement from a plugin.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandSuggestion {
    pub replacement: String,
    pub description: String,
}

/// Plugin API trait for Rust SDK plugins.
pub trait Plugin: Send + Sync {
    /// Called when the plugin is loaded.
    fn on_load(&mut self) {}

    /// Called when the plugin is unloaded.
    fn on_unload(&mut self) {}

    /// Called before a command runs.
    fn on_command(&mut self, _ctx: &CommandContext) -> HookResult {
        HookResult::Continue
    }

    /// Called when output is received.
    fn on_output(&mut self, _session_id: &str, _data: &[ u8]) {}

    /// Called when the working directory changes.
    fn on_directory_change(&mut self, _session_id: &str, _new_dir: &str) {}

    /// Called to render a sidebar panel.
    fn render_panel(&mut self, _ctx: &PanelContext) -> Option<Panel> {
        None
    }
}

/// Macro to declare a plugin entry point.
/// Usage:
/// ```rust,ignore
/// declare_plugin!(MyPlugin);
/// ```
#[macro_export]
macro_rules! declare_plugin {
    ($plugin_type:ty) => {
        #[no_mangle]
pub extern "C" fn _futureminal_plugin_create() -> *mut dyn $crate::sdk::Plugin {
            let boxed: Box<dyn $crate::sdk::Plugin> = Box::new(<$plugin_type>::default());
            Box::into_raw(boxed)
        }
    };
}
