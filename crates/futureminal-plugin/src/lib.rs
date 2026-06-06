//! Futureminal Plugin — WASM and Lua plugin host with sandboxing.
//!
//! Plugin types:
//! - **WASM Plugins**: Compiled to wasm32-wasi, run in Wasmtime sandbox.
//! - **Lua Plugins**: Scripts run via mlua with restricted API.
//!
//! Security model:
//! - Capabilities are opt-in (declared in plugin.toml).
//! - Filesystem access is restricted to declared paths.
//! - Network access is denied by default.
//! - Shell execution requires explicit user approval.

pub mod host;
pub mod manifest;
pub mod sandbox;
pub mod sdk;

use tracing::info;

/// Initialize the plugin subsystem.
pub fn init() {
    info!("futureminal-plugin v{} initialized", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init() {
        init();
    }
}
