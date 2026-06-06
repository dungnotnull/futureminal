# Futureminal Plugin SDK

## Overview

Plugins extend Futureminal via a secure, capability-based model. Plugins are compiled to **WASM** (any language) or written in **Lua**.

## Plugin Manifest

Every plugin requires a `plugin.toml`:

```toml
[plugin]
name = "git-enhanced"
version = "1.2.0"
description = "Git integration with AI commit messages"
author = "developer@example.com"
license = "MIT"

[plugin.runtime]
type = "wasm"
entry = "git_enhanced.wasm"

[plugin.permissions]
filesystem = ["read:$CWD", "read:~/.gitconfig"]
network = []
shell_exec = false
ai_context = true
render_panel = true
```

## Capabilities (Opt-in)

| Capability | Description |
|------------|-------------|
| `render_sidebar` | Render a left/right panel |
| `intercept_output` | Process stdout/stderr before display |
| `suggest_commands` | Add shell completions |
| `custom_keybindings` | Bind keyboard shortcuts |
| `ai_context_provider` | Inject additional context into AI prompts |
| `audit_hook` | Hook into the blockchain audit log |

## Security Sandbox

- **WASM plugins:** Fully sandboxed via Wasmtime + WASI. No filesystem/network access by default.
- **Lua plugins:** Restricted API via mlua. No shell exec without user permission.

## Rust SDK

```rust
use futureminal_plugin_sdk::prelude::*;

#[plugin_hook]
async fn on_command(ctx: &CommandContext) -> HookResult {
    HookResult::Continue
}
```

## CLI Commands

```bash
futureminal plugin search git
futureminal plugin install git-enhanced
futureminal plugin list
futureminal plugin update --all
```

## Registry

Official registry: `https://plugins.futureminal.dev`

## Key Files

- `crates/futureminal-plugin/src/lib.rs` — Plugin host and sandbox
- `crates/futureminal-plugin/src/sdk/` — Rust SDK
- `plugins/` — Built-in plugins (dogfood)
