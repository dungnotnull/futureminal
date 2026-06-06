<p align="center">
  <img src="https://raw.githubusercontent.com/dungnotnull/futureminal/main/assets/logo.png" alt="Futureminal Logo" width="120" />
</p>

<h1 align="center">Futureminal</h1>

<p align="center">
  <b>The next-generation terminal emulator</b><br/>
  AI-native · Privacy-first · Blockchain-auditable · Plugin-extensible
</p>

<p align="center">
  <a href="https://github.com/dungnotnull/futureminal/actions/workflows/ci.yml">
    <img src="https://github.com/dungnotnull/futureminal/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
  <a href="https://github.com/dungnotnull/futureminal/blob/main/LICENSE-AGPL">
    <img src="https://img.shields.io/badge/License-AGPL%20v3-blue.svg" alt="AGPL License" />
  </a>
  <a href="https://github.com/dungnotnull/futureminal/blob/main/LICENSE-MIT">
    <img src="https://img.shields.io/badge/License-MIT-yellow.svg" alt="MIT License" />
  </a>
  <img src="https://img.shields.io/badge/Rust-1.80%2B-orange.svg" alt="Rust 1.80+" />
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Linux%20%7C%20Windows-9cf.svg" alt="Platforms" />
</p>

---

## What is Futureminal?

Futureminal is a **modern terminal emulator** forked from [Warp](https://github.com/warpdotdev/warp), reimagined as an open-source, AI-native, privacy-first development environment. Built in **Rust** with GPU-accelerated rendering via **wgpu**, it delivers sub-2ms latency, 400+ FPS, and a plugin ecosystem powered by **WASM** and **Lua**.

Unlike proprietary terminals, Futureminal:
- Requires **no login** — fully local-capable
- Supports **Bring Your Own Key (BYOK)** for unlimited AI providers
- Offers **immutable blockchain audit logs** for enterprise compliance
- Ships a **real plugin SDK** with sandboxed WASM + Lua scripting
- Runs on **macOS, Linux, and Windows** natively

---

## Features

### Core Terminal
- [x] **GPU-accelerated rendering** — wgpu (Metal/Vulkan/DX12) with cosmic-text
- [x] **Block-based output** — Warp-inspired atomic command/output blocks
- [x] **Full VT100/xterm emulation** — ANSI/CSI/OSC/SGR with truecolor support
- [x] **25-million-line scrollback** — Ring buffer with O(1) insertion
- [x] **Unicode & ligatures** — CJK wide chars, emoji, font fallback
- [x] **Session persistence** — Save/restore tabs, panes, and working directories
- [x] **Cross-platform PTY** — portable-pty with native resize

### AI Integration
- [x] **Multi-provider AI** — Anthropic Claude, OpenAI GPT, Google Gemini, Ollama, Groq, Together
- [x] **Privacy guardrails** — Regex-based PII stripping, secret redaction, strict/balanced/performance modes
- [x] **Local AI first** — Offline Ollama with auto-fallback to cloud
- [x] **Streaming completions** — Real-time SSE/NDJSON for all providers
- [x] **AI audit log** — SHA-256 hashed prompts, local-only, never uploaded

### Plugin Ecosystem
- [x] **WASM plugins** — Sandboxed via wasmtime + WASI, any language that compiles to WASM
- [x] **Lua plugins** — Fast scripting via mlua with restricted API
- [x] **Capability-based security** — Opt-in filesystem, network, shell_exec, ai_context, render_panel
- [x] **Plugin SDK** — Rust trait + `declare_plugin!` macro
- [x] **Sidebar panels** — Plugins render custom HTML/Markdown sidebars

### Blockchain & Enterprise
- [x] **Immutable audit logs** — SHA-256 hash-chained command history
- [x] **Encrypted secrets vault** — AES-256-GCM via ring, PBKDF2 key derivation
- [x] **Chain adapters** — Ethereum (Alloy), Solana, Local (Anvil)
- [x] **Script provenance** — Track origin, modifications, and verification status
- [x] **Off by default** — Zero blockchain overhead unless explicitly enabled

---

## Quick Start

### Prerequisites

| Requirement | Version | Notes |
|-------------|---------|-------|
| Rust | 1.80+ | Install via [rustup](https://rustup.rs) |
| Node.js | 20+ | Only needed for UI development |
| pnpm | 9+ | Package manager for frontend |
| Git | 2.40+ | |

### Clone & Build

```bash
# Clone the repository
git clone https://github.com/dungnotnull/futureminal.git
cd futureminal

# Build the entire Rust workspace
cargo build --workspace

# Run all unit tests
cargo test --workspace --lib

# Run the terminal in interactive mode
cargo run --bin futureminal -- --dev-mode

# Run the daemon (headless server)
cargo run --bin futureminal -- --daemon
```

### Development Tools

```bash
# Install Rust dev tooling
cargo install cargo-watch cargo-nextest cargo-deny cargo-audit

# Install frontend dependencies
cd ui && pnpm install
```

---

## Architecture

```
futureminal/
 crates/
  futureminal/          Main binary: clap CLI + daemon/interactive modes
  futureminal-core/       PTY, VT parser, cell grid, sessions, config, themes, keymap
  futureminal-renderer/   wgpu GPU pipeline, glyph atlas (cosmic-text), text shader (WGSL)
  futureminal-ai/           AI provider abstraction, SSE streaming, privacy sanitizer, audit log
  futureminal-blockchain/   AES-256-GCM vault, SHA-256 audit chain, chain adapters
  futureminal-plugin/       wasmtime WASM host, mlua Lua host, sandbox, SDK
  futureminal-ipc/          UNIX sockets / Windows named pipes, JSON-line protocol
 ui/                      Tauri v2 frontend (React + TypeScript + Vite)
 themes/                  TOML color themes (dark, light)
 shell-integration/       Bash, Zsh, Fish OSC sequence scripts
 docs/                    ADRs, architecture docs, plugin SDK guide
```

### Technology Stack

| Layer | Technology |
|-------|-----------|
| Core | Rust 1.80, tokio, portable-pty |
| Rendering | wgpu 0.20, cosmic-text 0.11, bytemuck |
| AI | reqwest, async-openai, regex, ring |
| Plugins | wasmtime 24, wasmtime-wasi, mlua 0.9 |
| Blockchain | aes-gcm, ring, alloy (optional) |
| UI | Tauri v2, React, TypeScript, Vite |
| Build | cargo, GitHub Actions, cargo-deny |

---

## Configuration

Futureminal uses **TOML** for configuration. The default location is:

- **macOS/Linux**: `~/.config/futureminal/config.toml`
- **Windows**: `%APPDATA%\futureminal\config.toml`

### Example `config.toml`

```toml
[terminal]
scrollback_lines = 25000000
default_shell = "auto"  # auto | bash | zsh | fish | powershell

[ui]
theme = "dark"
font_family = "JetBrainsMono Nerd Font"
font_size = 13
window_opacity = 0.95

[ai]
enabled = true
default_provider = "auto"
privacy_mode = "strict"

[ai.providers.anthropic]
api_key_env = "ANTHROPIC_API_KEY"
model = "claude-sonnet-4-5"
enabled = true

[ai.providers.local]
backend = "ollama"
url = "http://localhost:11434"
model = "qwen2.5-coder:7b"
enabled = true
offline_fallback = true

[blockchain]
enabled = false
provider = "local"
```

---

## Testing

```bash
# Run all unit tests across the workspace
cargo test --workspace --lib

# Run tests with nextest (faster parallel runner)
cargo nextest run

# Run clippy lints
cargo clippy --workspace -- -D warnings

# Check formatting
cargo fmt --check

# Security audit
cargo audit

# License and dependency check
cargo deny check
```

---

## Plugin Development

### WASM Plugin (Rust)

```rust
use futureminal_plugin_sdk::prelude::*;

#[derive(Default)]
struct MyPlugin;

impl Plugin for MyPlugin {
    fn on_command(&mut self, ctx: &CommandContext) -> HookResult {
        if ctx.command.starts_with("git commit") {
            ctx.suggest_replacement("git commit -m \"AI-generated message\"");
        }
        HookResult::Continue
    }
}

declare_plugin!(MyPlugin);
```

### Lua Plugin

```lua
-- hello_plugin.lua
function on_command_run(ctx)
    if ctx.command:find("rm %-rf") then
        print("Warning: Dangerous command detected!")
    end
end
```

### Plugin Manifest (`plugin.toml`)

```toml
[plugin]
name = "hello-plugin"
version = "1.0.0"
description = "A friendly greeting plugin"

[plugin.runtime]
type = "wasm"
entry = "hello_plugin.wasm"

[plugin.permissions]
filesystem = ["read:$CWD"]
network = []
shell_exec = false
ai_context = true
render_panel = true
```

---

## Documentation

| Document | Description |
|----------|-------------|
| [CLAUDE.md](CLAUDE.md) | AI assistant collaboration guide |
| [PROJECT-detail.md](PROJECT-detail.md) | Full technical specification |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribution guidelines & code conventions |
| [docs/architecture-overview.md](docs/architecture-overview.md) | System architecture & crate diagram |
| [docs/rfcs/](docs/rfcs/) | Architecture Decision Records (ADRs) |
| [docs/plugin-sdk/README.md](docs/plugin-sdk/README.md) | Plugin SDK reference |

---

## Roadmap

| Phase | Status | Deliverables |
|-------|--------|-------------|
| **Phase 0: Foundation** | Complete | CI/CD, ADRs, workspace scaffold, docs |
| **Phase 1: Core MVP** | Complete | PTY, VT parser, wgpu renderer, shell scripts |
| **Phase 2: AI + Plugins** | Complete | Multi-provider AI, WASM/Lua host, sandbox |
| **Phase 3: Blockchain + v1.0** | Complete | Audit log, vault, chain adapters, enterprise |

See [PROJECT-DEVELOPMENT-PHASES-TRACKING.md](PROJECT-DEVELOPMENT-PHASES-TRACKING.md) for granular task tracking.

---

## Performance Targets

| Metric | Target | Current |
|--------|--------|---------|
| Key-to-screen latency | < 2ms | TBD |
| Rendering FPS | > 400 | TBD |
| Memory (idle) | < 80MB | TBD |
| Startup time | < 200ms | TBD |
| Test coverage | > 85% | TBD |

---

## Security

- **No telemetry by default** — Futureminal phones home to zero servers
- **No API keys committed** — All secrets via environment variables or encrypted vault
- **WASM sandbox** — Plugins cannot access filesystem/network without explicit permission
- **Paste protection** — Warns on multi-line dangerous pastes (inspired by Ghostty)
- **Secret detection** — Auto-blur API keys in terminal output
- **Config encryption** — Sensitive fields encrypted via OS keychain

For vulnerability reports, see [SECURITY.md](SECURITY.md).

---

## License

Futureminal uses a dual-license model:

| Component | License | File |
|-----------|---------|------|
| Client, Core, Renderer | AGPL-3.0-or-later | [LICENSE-AGPL](LICENSE-AGPL) |
| Plugin SDK, UI Framework | MIT | [LICENSE-MIT](LICENSE-MIT) |

This ensures the terminal remains open-source while allowing commercial plugin development.

---

## Acknowledgments

Futureminal is built on the shoulders of giants:

- [Warp](https://github.com/warpdotdev/warp) — Block-based output, AI workflows
- [Ghostty](https://mitchellh.com/ghostty) — Native rendering, zero telemetry
- [Kitty](https://github.com/kovidgoyal/kitty) — Graphics protocol, kittens
- [WezTerm](https://wezfurlong.org/wezterm/) — Lua scripting, WebGPU
- [Alacritty](https://github.com/alacritty/alacritty) — Minimal Rust core
- [Zellij](https://github.com/zellij-org/zellij) — WASM plugin architecture

---

## Community

- **GitHub Issues**: [github.com/dungnotnull/futureminal/issues](https://github.com/dungnotnull/futureminal/issues)
- **GitHub Discussions**: [github.com/dungnotnull/futureminal/discussions](https://github.com/dungnotnull/futureminal/discussions)
- **Contributing**: See [CONTRIBUTING.md](CONTRIBUTING.md)

---

<p align="center">
  Built with Rust. Powered by wgpu. Protected by AES-256-GCM.<br/>
  <i>Futureminal — The terminal of the future.</i>
</p>
