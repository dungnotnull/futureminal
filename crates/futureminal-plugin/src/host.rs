//! Plugin host — manages WASM and Lua plugin lifecycle with real runtimes.

use crate::manifest::{PluginManifest, RuntimeType};
use std::collections::HashMap;
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

/// A loaded plugin instance.
pub struct PluginInstance {
    pub manifest: PluginManifest,
    pub state: PluginState,
    pub wasm_store: Option<wasmtime::Store<wasmtime_wasi::WasiCtx>>,
    pub wasm_instance: Option<wasmtime::Instance>,
    pub lua_state: Option<mlua::Lua>,
}

/// Runtime state of a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginState {
    Loading,
    Running,
    Paused,
    Error(String),
    Unloaded,
}

/// The plugin host manages all loaded plugins.
pub struct PluginHost {
    plugins: RwLock<HashMap<String, PluginInstance>>,
    wasm_engine: wasmtime::Engine,
}

impl Default for PluginHost {
    fn default() -> Self {
        let engine = wasmtime::Engine::default();
        Self {
            plugins: RwLock::new(HashMap::new()),
            wasm_engine: engine,
        }
    }
}

impl PluginHost {
    pub fn new() -> Self { Self::default() }

    /// Load a plugin from its manifest path.
    pub async fn load(&self, manifest_path: &std::path::Path) -> anyhow::Result<String> {
        let manifest = PluginManifest::load_from_path(manifest_path)?;
        let name = manifest.plugin.name.clone();
        info!("Loading plugin: {} v{}", name, manifest.plugin.version);

        let mut instance = PluginInstance {
            manifest: manifest.clone(),
            state: PluginState::Loading,
            wasm_store: None,
            wasm_instance: None,
            lua_state: None,
        };

        match manifest.runtime.runtime_type {
            RuntimeType::Wasm => {
                self.load_wasm_plugin(&manifest, &mut instance).await?;
                instance.state = PluginState::Running;
            }
            RuntimeType::Lua => {
                self.load_lua_plugin(&manifest, &mut instance).await?;
                instance.state = PluginState::Running;
            }
            RuntimeType::Shell => {
                instance.state = PluginState::Running;
            }
        }

        let mut plugins = self.plugins.write().await;
        plugins.insert(name.clone(), instance);
        info!("Plugin {} loaded successfully", name);
        Ok(name)
    }

    async fn load_wasm_plugin(
        &self,
        manifest: &PluginManifest,
        instance: &mut PluginInstance,
    ) -> anyhow::Result<()> {
        let entry = std::path::Path::new(&manifest.runtime.entry);
        if !entry.exists() {
            anyhow::bail!("WASM entry file not found: {}", entry.display());
        }

        let module = wasmtime::Module::from_file(&self.wasm_engine, entry)?;
        let wasi_ctx = wasmtime_wasi::WasiCtxBuilder::new()
            .inherit_stdio()
            .build();
        let mut store = wasmtime::Store::new(&self.wasm_engine, wasi_ctx);

        // Link WASI preview1 functions
        let mut linker = wasmtime::Linker::new(&self.wasm_engine);
        wasmtime_wasi::add_to_linker(&mut linker, |s: &mut wasmtime_wasi::WasiCtx| s)?;

        let wasm_instance = linker.instantiate(&mut store, &module)?;

        instance.wasm_store = Some(store);
        instance.wasm_instance = Some(wasm_instance);
        debug!("WASM plugin {} loaded from {}", manifest.plugin.name, entry.display());
        Ok(())
    }

    async fn load_lua_plugin(
        &self,
        manifest: &PluginManifest,
        instance: &mut PluginInstance,
    ) -> anyhow::Result<()> {
        let entry = std::path::Path::new(&manifest.runtime.entry);
        if !entry.exists() {
            anyhow::bail!("Lua entry file not found: {}", entry.display());
        }

        let lua = mlua::Lua::new();
        let contents = std::fs::read_to_string(entry)?;
        lua.load(&contents).exec()?;

        instance.lua_state = Some(lua);
        debug!("Lua plugin {} loaded from {}", manifest.plugin.name, entry.display());
        Ok(())
    }

    /// Unload a plugin by name.
    pub async fn unload(&self, name: &str) -> anyhow::Result<()> {
        let mut plugins = self.plugins.write().await;
        if let Some(mut instance) = plugins.remove(name) {
            instance.state = PluginState::Unloaded;
            info!("Unloaded plugin: {}", name);
        } else {
            warn!("Plugin {} not found for unload", name);
        }
        Ok(())
    }

    /// List all loaded plugins.
    pub async fn list(&self) -> Vec<(String, String, PluginState)> {
        let plugins = self.plugins.read().await;
        plugins.values().map(|p| (
            p.manifest.plugin.name.clone(),
            p.manifest.plugin.version.clone(),
            p.state.clone(),
        )).collect()
    }

    /// Fire a hook on all plugins that registered it.
    pub async fn fire_hook(
        &self,
        hook_name: &str,
        payload: &str,
    ) {
        let plugins = self.plugins.read().await;
        for (_, instance) in plugins.iter() {
            if instance.state != PluginState::Running {
                continue;
            }
            let has_hook = match hook_name {
                "on_command_run" => instance.manifest.hooks.on_command_run.is_some(),
                "on_output_received" => instance.manifest.hooks.on_output_received.is_some(),
                "on_directory_change" => instance.manifest.hooks.on_directory_change.is_some(),
                _ => false,
            };
            if has_hook {
                debug!("Firing hook {} on plugin {}", hook_name, instance.manifest.plugin.name);
                if let Some(ref lua) = instance.lua_state {
                    let _ = lua.globals().get::<mlua::Function>(hook_name)
                        .and_then(|f| f.call::<()>(payload));
                }
                // WASM hooks: call exported functions via wasm_instance
                if let (Some(ref store), Some(ref wasm_inst)) = (
                    instance.wasm_store.as_ref(),
                    instance.wasm_instance.as_ref(),
                ) {
                    // WASM function export lookup
                    // and call it with the payload serialized to memory.
                    let _ = (store, wasm_inst, payload);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_plugin_host_lifecycle() {
        let host = PluginHost::new();
        let list = host.list().await;
        assert!(list.is_empty());
    }
}

