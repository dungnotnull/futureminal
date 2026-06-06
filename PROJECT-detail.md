# PROJECT-detail.md — Futureminal: Full Technical Specification

> **Futureminal** — The next-generation terminal: AI-native, Privacy-first,
> Blockchain-auditable, Plugin-extensible.

---

## Table of Contents

1. [Vision & Goals](#1-vision--goals)
2. [Inspiration Analysis](#2-inspiration-analysis)
3. [Overall Architecture](#3-overall-architecture)
4. [Feature Details](#4-feature-details)
5. [AI Integration](#5-ai-integration)
6. [Blockchain Integration](#6-blockchain-integration)
7. [Plugin System](#7-plugin-system)
8. [Performance Targets](#8-performance-targets)
9. [Privacy & Security Model](#9-privacy--security-model)
10. [Tech Stack](#10-tech-stack)
11. [Improvements Over Warp](#11-improvements-over-warp)

---

## 1. Vision & Goals

### Vision

> *"A terminal is not just a place to type commands — it is the command center
> for the digital work of the next generation of developers."*

Futureminal aims to be:
- **The most intelligent terminal** without sacrificing privacy
- **The fastest terminal** in the feature-rich tier (target: on par with Ghostty)
- **The most extensible terminal** with a multi-language plugin ecosystem
- **The most trustworthy terminal** with an immutable audit trail for enterprise environments

### Core Values

| Value | Meaning |
|-------|---------|
| **Privacy by Default** | No terminal data sent to servers unless the user explicitly opts in |
| **Local-first** | All AI can run fully offline using local models |
| **Open Everything** | AGPLv3 client, MIT plugin SDK, no vendor lock-in |
| **Speed as Feature** | <2ms key-to-screen latency, >400 FPS rendering target |
| **Composable** | Every feature can be scripted, automated, and extended |

---

## 2. Inspiration Analysis

### 2.1 Warp (Base Fork)

**What we keep:**
- Block-based output model (command input + output = atomic "block")
- Agentic development environment concept
- Rust-based GPU rendering pipeline
- Workflow sharing / team collaboration model

**What we improve:**
- ❌ Remove mandatory login → ✅ Fully local-capable
- ❌ Remove Warp cloud AI vendor lock-in → ✅ BYOK (Bring Your Own Key)
- ❌ Limited plugin system → ✅ WASM-based full plugin ecosystem
- ❌ Closed roadmap → ✅ Public RFC process
- ❌ No native Windows → ✅ Cross-platform target (Windows, macOS, Linux)

### 2.2 Ghostty (Performance & Simplicity)

**Learnings:**
- Native rendering per OS (Metal/GTK4) for pixel-perfect UI
- Simple key-value config format (adopted but elevated to TOML with schema)
- Zero telemetry by default philosophy
- Extremely large scrollback buffer (25M lines target)
- Clipboard paste protection (detects dangerous pastes)

**Additional improvements:**
- Add GUI config editor (Ghostty lacks this)
- Add native session persistence (no tmux required)

### 2.3 Kitty (Protocol & Plugin Model)

**Learnings:**
- **Kitty Graphics Protocol** — display images and video previews inside the terminal
- **Kittens** — lightweight plugin model where each kitten is a standalone executable
- Remote control API over UNIX socket
- Hyperlink support (OSC 8)
- Best-in-class Unicode & ligature rendering

**Additional improvements:**
- Kitty kittens only support Python — we expand to WASM (any language)

### 2.4 WezTerm (Scripting & Remote Workflows)

**Learnings:**
- **Lua scripting** for automation and custom keybindings
- **WebGPU front-end** — WebGPU/Metal/Vulkan/DX12 fallback chain
- **SSH domains** — manage remote sessions like local tabs
- **Native multiplexer** (no tmux required if you don't want it)
- **Event system** — on_tab_created, on_window_close, etc.

**Additional improvements:**
- Add AI-powered SSH session management
- Blockchain-signed SSH session logs (for enterprise audit)

### 2.5 Alacritty (Minimal Core)

**Learnings:**
- ~30MB memory footprint — efficient Rust core
- Don't add features unless necessary (YAGNI principle)
- Config validation with helpful error messages

### 2.6 Zellij (Plugin Architecture)

**Learnings:**
- **WASM plugin sandbox** — plugins cannot access arbitrary filesystem/network
- **Layout system** — declarative layouts using KDL
- Clear permission model for each plugin capability

---

## 3. Overall Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                     FUTUREMINAL                                 │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │                    UI Layer                             │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌───────┐  │   │
│  │  │ Block    │  │ AI Panel │  │ Plugin   │  │ Theme │  │   │
│  │  │ Renderer │  │ Sidebar  │  │ Panels   │  │ Eng.  │  │   │
│  │  └──────────┘  └──────────┘  └──────────┘  └───────┘  │   │
│  └─────────────────────────────────────────────────────────┘   │
│                           │ IPC                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │                   Core Daemon                           │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐             │   │
│  │  │  PTY     │  │  Shell   │  │ Session  │             │   │
│  │  │  Manager │  │  Parser  │  │ Manager  │             │   │
│  │  └──────────┘  └──────────┘  └──────────┘             │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐             │   │
│  │  │  AI      │  │ Plugin   │  │Blockchain│             │   │
│  │  │  Router  │  │  Host    │  │  Logger  │             │   │
│  │  └──────────┘  └──────────┘  └──────────┘             │   │
│  └─────────────────────────────────────────────────────────┘   │
│                           │                                     │
│  ┌──────────┐  ┌─────────────────┐  ┌────────────────────┐    │
│  │  GPU     │  │   AI Providers  │  │  Chain Adapters    │    │
│  │ Renderer │  │ (Local + Cloud) │  │ (ETH/SOL/Local)    │    │
│  └──────────┘  └─────────────────┘  └────────────────────┘    │
└─────────────────────────────────────────────────────────────────┘
```

### 3.1 Core Daemon

Background process responsible for:
- PTY lifecycle (spawn, resize, kill)
- Shell state parsing (working directory, env, exit codes)
- Session persistence (save/restore sessions across restarts)
- IPC server (UI connects via UNIX domain socket)
- Plugin host process management

### 3.2 GPU Renderer

- Uses `wgpu` (Rust WebGPU) with backends: Metal (macOS), Vulkan (Linux), DX12 (Windows)
- Font rendering: `cosmic-text` or `swash` (Unicode shaping, ligatures, emoji)
- Target: >400 FPS, <2ms input latency
- Kitty Graphics Protocol support (images, animated GIFs inside terminal)

### 3.3 AI Router

- Fully provider-agnostic abstraction layer
- Local inference: Ollama, LM Studio, llama.cpp
- Cloud: Anthropic, OpenAI, Gemini, Groq, Mistral, Together.ai, Cohere
- Custom: any OpenAI-compatible endpoint
- Auto-routing: selects provider based on privacy settings, cost, latency

---

## 4. Feature Details

### 4.1 Block-Based Output (Inherited from Warp, enhanced)

```
┌─────────────────────────────────────────────────┐
│ $ git log --oneline --graph -20                  │  ← Input Block
├─────────────────────────────────────────────────┤
│ * a1b2c3d feat: add blockchain audit logger      │
│ * d4e5f6g fix: GPU crash on M3 chip              │  ← Output Block
│ ...                                              │
│                                         [📋][🔗] │  ← Actions
└─────────────────────────────────────────────────┘
```

**Improvements over Warp:**
- Blocks can be **pinned** (anchored at top for quick reference)
- Blocks can be **shared** via link (optional, encrypted)
- Blocks have **AI annotations** — automatically explains complex output
- Blocks have **diff mode** — compare output between two commands
- Block export: PNG, SVG, Markdown, HTML
- **Fold/unfold** long output (smart truncation with expand button)
- **Block search** — full-text search across entire session history

### 4.2 Smart Command Input

- **Natural language → command:** "find files larger than 100MB in /home" → `find /home -size +100M`
- **Inline AI explain:** hover over a command to see an explanation
- **Risk scoring:** automatically warns about dangerous commands (rm -rf, dd, chmod 777)
- **Command diff:** compare two similar commands before running
- **Multi-line editing** with syntax highlighting
- **Vim/Emacs keybinding modes**
- **History search** with fuzzy matching (fzf-style)
- **Contextual completions** based on project type (git repo, node project, etc.)

### 4.3 Session Management

- **Named sessions** — name sessions for easy retrieval
- **Session persistence** — restart the terminal; your session is still there
- **Session templates** — define default layouts and commands per project
- **Session sharing** — share session state with a teammate (opt-in, E2E encrypted)
- **Automatic reconnect** for dropped SSH sessions
- **Workspace concept** — group sessions by project/context

### 4.4 Native Multiplexer (No tmux required)

- **Tabs** with custom names and colors
- **Panes** — horizontal/vertical splits, resize, swap
- **Layouts** — declarative layout definitions (save and reuse)
- **Broadcast** — type once into multiple panes (for cluster management)
- **Focus follows mouse** option

### 4.5 Image & Media Protocol

- **Kitty Graphics Protocol** — display PNG/JPEG/WEBP/AVIF images
- **Animated GIF** support inside the terminal
- **Sixel** backward compatibility
- **Image preview** for file managers (yazi, ranger integration)
- **Plot rendering** — matplotlib, gnuplot output displayed inline
- **PDF page preview** (first page) via pdfimages

### 4.6 Remote Workflows

- **SSH Session Manager** — GUI for managing SSH connections
- **SSH config import** — automatically reads `~/.ssh/config`
- **Jump host support** — ProxyJump chains
- **Key management** — SSH agent, 1Password, Bitwarden integration
- **Remote file browser** — SFTP integrated sidebar
- **Port forwarding manager** — UI for local/remote/dynamic forwarding
- **mosh integration** — for unstable connections

### 4.7 Theme & Customization

- **Built-in theme editor** (GUI, no manual file editing required)
- **Theme marketplace** — import/export/share themes
- **Custom shaders** (GLSL/WGSL) for visual effects
- **Background images/video** (blurred, opacity control)
- **Per-profile themes** — different theme for SSH vs local sessions
- **Color scheme generator** from wallpaper (dominant color extraction)
- **Nerd Fonts** built-in — no separate installation needed
- **Font ligatures** full support

### 4.8 Developer Tools Sidebar

Collapsible sidebar containing:
- **File tree** of the working directory
- **Git status** panel (staged/unstaged files, diff viewer)
- **Process monitor** — CPU/RAM of child processes
- **Environment variables** viewer/editor
- **Secrets vault** — view secret names (not values) currently active
- **AI chat** panel — chat with AI about the current context
- **Port watcher** — list of ports currently listening

---

## 5. AI Integration

### 5.1 Multi-Provider Architecture

```toml
# config.toml
[ai]
enabled = true
default_provider = "auto"   # automatically selects the best provider
privacy_mode = "strict"     # strict | balanced | performance

[ai.providers.anthropic]
api_key_env = "ANTHROPIC_API_KEY"
model = "claude-sonnet-4-5"
enabled = true

[ai.providers.local]
backend = "ollama"          # ollama | lm_studio | llamacpp
url = "http://localhost:11434"
model = "qwen2.5-coder:7b"
enabled = true
offline_fallback = true     # Used when no internet connection

[ai.providers.openai_compatible]
url = "https://api.groq.com/openai/v1"
api_key_env = "GROQ_API_KEY"
model = "llama-3.3-70b-versatile"
enabled = false
```

### 5.2 AI Use Cases

#### Command Generation & Explanation

```
User: "compress this directory into tar.gz excluding node_modules"

AI: tar --exclude='./node_modules' -czf archive.tar.gz .
    ↳ Excludes node_modules to reduce size
    ↳ -c: create, -z: gzip, -f: filename
    [Run] [Explain more] [Alternative commands]
```

#### Error Explanation & Fix Suggestion

```
$ npm install
npm ERR! code EACCES
npm ERR! permission denied

AI: Permission error. 3 ways to fix:
    1. [Recommended] Set npm prefix to user directory:
       npm config set prefix '~/.npm-global'
    2. Fix ownership: sudo chown -R $(whoami) /usr/local/lib/node_modules
    3. Use nvm to manage Node (recommended for dev)
    [Apply fix 1] [Show details] [Search Stack Overflow]
```

#### Agentic Task Execution

```
User: "set up a new Node.js project with TypeScript, ESLint, Prettier, and Jest"

AI will:
1. Analyze the request
2. Create a plan (displayed for user confirmation)
3. Execute each step, pausing on errors
4. Report the result
```

#### Context-Aware Completions

AI knows about:
- Working directory and git repo state
- Recently opened/edited files
- Command history in the current session
- Currently active environment variables
- Recent errors

### 5.3 Privacy Guardrails

```rust
// futureminal-ai/src/sanitizer.rs
pub fn sanitize_for_cloud(input: &str) -> String {
    // Strip potential secrets (API keys, passwords, tokens)
    let stripped = SECRET_PATTERNS.replace_all(input, "[REDACTED]");
    // Strip IP addresses if privacy_mode = strict
    // Strip absolute file paths
    // Strip usernames from paths
    stripped.to_string()
}
```

Strict mode: Only sends the error message and command structure — never file contents or full output.

### 5.4 AI Audit Log

All AI interactions are logged locally:
```json
{
  "timestamp": "2026-06-04T10:23:45Z",
  "provider": "anthropic",
  "model": "claude-sonnet-4-5",
  "prompt_hash": "sha256:abc...",  // Hash only — content never stored
  "tokens_used": 1234,
  "response_time_ms": 890,
  "action_taken": "command_generated",
  "user_accepted": true
}
```

---

## 6. Blockchain Integration

> **Off by default.** Only enabled when the user/org explicitly configures it.
> Designed for enterprise and security-conscious developers.

### 6.1 Use Cases

#### 6.1.1 Immutable Command Audit Log

```
Each command is hashed and chained into a linked list:

Block_N:
  command: "sudo systemctl restart nginx"
  timestamp: 1717490625
  working_dir: "/etc/nginx"
  exit_code: 0
  prev_hash: "0xabc..."
  hash: "0xdef..."        ← Anchored to the blockchain periodically
```

Used for:
- Compliance (SOC 2, HIPAA, PCI-DSS)
- Incident forensics — prove which commands were run
- Team accountability in shared environments

#### 6.1.2 Encrypted Secrets Vault with Blockchain Notarization

```toml
[blockchain.vault]
# Secrets are encrypted locally; metadata is notarized on-chain
encrypt_algorithm = "AES-256-GCM"
key_derivation = "argon2id"
notarize_on_create = true   # Write timestamp to chain when secret is created
notarize_on_access = true   # Log when secret is read
```

#### 6.1.3 Script Provenance Tracking

```bash
# Run a script with origin verification
futureminal run --verify-provenance setup.sh

# Output:
# ✅ Script hash verified on-chain
# 📝 Created: 2026-05-01 by alice@company.com
# 🔗 Chain tx: 0x123...
# ⚠️  Modified 3 times since creation
```

#### 6.1.4 Decentralized Config Sharing (Team Feature)

Share terminal configs/themes via IPFS:
```bash
futureminal config publish --name "company-dev-setup"
# → ipfs://QmXxx...

futureminal config import ipfs://QmXxx...
```

### 6.2 Supported Chains

```toml
[blockchain.adapter]
type = "local"              # local | ethereum | solana | polygon

# Local (default when enabled, uses Anvil)
[blockchain.local]
auto_start = true           # Automatically start local node
port = 8545

# Ethereum Mainnet/L2
[blockchain.ethereum]
rpc_url = "${ETH_RPC_URL}"
chain_id = 1                # 1=mainnet, 137=polygon, 42161=arbitrum
contract_address = ""       # Futureminal audit contract

# Solana
[blockchain.solana]
rpc_url = "https://api.mainnet-beta.solana.com"
commitment = "confirmed"
```

### 6.3 Cost Management

- Audit logs are **batched** before sending to mainnet (reduces gas cost)
- **L2/sidechain** is the default for daily operations
- **Local chain** for dev environments (free, instant)
- Users have full control over frequency and which chain is used

---

## 7. Plugin System

### 7.1 Plugin Types

| Type | Runtime | Language | Use case |
|------|---------|---------|---------|
| **WASM Plugin** | wasmtime | Rust, C, Go, AssemblyScript, ... | Complex logic, UI panels |
| **Lua Plugin** | mlua | Lua 5.4 | Scripting, automation, keybindings |
| **Shell Plugin** | Native | Bash/Zsh/Fish | Simple hooks, completions |

### 7.2 Plugin Manifest

```toml
# plugin.toml
[plugin]
name = "git-enhanced"
version = "1.2.0"
description = "Git integration with AI commit messages"
author = "developer@example.com"
license = "MIT"
homepage = "https://github.com/example/futureminal-git"

[plugin.runtime]
type = "wasm"
entry = "git_enhanced.wasm"

[plugin.permissions]
filesystem = ["read:$CWD", "read:~/.gitconfig"]
network = []          # No network access needed
shell_exec = false    # Cannot exec shell commands directly
ai_context = true     # Can inject context into AI prompts
render_panel = true   # Can render a sidebar panel

[plugin.hooks]
on_command_run = "on_command"
on_output_received = "on_output"
on_directory_change = "on_dir_change"
```

### 7.3 Plugin API (Rust SDK)

```rust
use futureminal_plugin_sdk::prelude::*;

#[plugin_hook]
async fn on_command(ctx: &CommandContext) -> HookResult {
    if ctx.command.starts_with("git commit") {
        // Suggest AI-generated commit message
        let diff = ctx.get_staged_diff().await?;
        let message = ai_generate_commit_message(&diff).await?;
        ctx.suggest_command_replacement(
            format!("git commit -m \"{}\"", message)
        );
    }
    HookResult::Continue
}

#[panel_renderer]
fn render_git_panel(ctx: &PanelContext) -> Panel {
    Panel::new("Git Status")
        .with_content(render_git_status(ctx))
        .with_width(PanelWidth::Fixed(30))
}
```

### 7.4 Plugin Marketplace

```bash
# CLI
futureminal plugin search git
futureminal plugin install git-enhanced
futureminal plugin list
futureminal plugin update --all

# Config
[plugins]
sources = [
  "https://plugins.futureminal.dev",   # Official registry
  "https://my-company.com/plugins",    # Private registry
]
```

---

## 8. Performance Targets

| Metric | Target | Baseline (Warp) | Reference |
|--------|--------|----------------|-----------|
| Key-to-screen latency | <2ms | ~5ms | Ghostty: ~2ms |
| Rendering throughput | >400 FPS | ~160 FPS | Ghostty: ~407 FPS |
| Memory (idle) | <80MB | ~200MB | Alacritty: ~30MB |
| Memory (heavy use) | <300MB | ~500MB | — |
| Startup time | <200ms | ~800ms | Ghostty: <100ms |
| Scrollback buffer | 25M lines | 10M lines | Ghostty: 25M |
| History search | <50ms (1M lines) | — | — |

### Performance Strategy

- **Rust all the way down** — no Electron, no Node.js in the hot path
- **Zero-copy PTY reads** wherever possible
- **Ring buffer** for scrollback (no linear buffer allocation)
- **GPU text rendering** with glyph atlas caching
- **Lazy rendering** — only render the visible area + small buffer
- **Async everything** — AI, blockchain, and plugin calls never block the UI thread

---

## 9. Privacy & Security Model

### 9.1 Data Classification

| Data type | Stored locally | Sent to cloud | Written to blockchain |
|-----------|---------------|--------------|----------------------|
| Command history | ✅ (encrypted) | ❌ default | Optional |
| Command output | ✅ (session only) | ❌ | ❌ |
| AI prompts | ✅ hash only | ✅ (sanitized) | Optional hash |
| Secrets/env vars | ✅ (vault) | ❌ never | Optional notarize |
| SSH keys | ✅ (OS keychain) | ❌ never | ❌ |
| Usage telemetry | Optional | Optional opt-in | ❌ |

### 9.2 Threat Model

**Threats protected against:**
- Accidental secret exposure in command output
- AI provider seeing sensitive data
- Supply chain attacks via plugins
- Session hijacking

**Out of scope (documented):**
- Compromised OS keychain
- User deliberately copying secrets
- Physical access attacks

### 9.3 Security Features

- **Secret detection:** Regex + ML to detect API keys, tokens in output → auto-blur
- **Paste protection:** Warns when pasting multi-line commands (Ghostty-inspired)
- **Plugin sandboxing:** WASM plugins cannot escape the sandbox
- **Update verification:** Binary updates are signed and verified (Sigstore)
- **Config encryption:** Sensitive config fields are encrypted using the OS keychain

---

## 10. Tech Stack

### Core (Rust)

```toml
[dependencies]
# Async runtime
tokio = { version = "1", features = ["full"] }

# GPU rendering
wgpu = "22"
cosmic-text = "0.12"       # Font rendering

# PTY / Shell
portable-pty = "0.8"
nix = "0.29"               # Unix syscalls

# AI
reqwest = { version = "0.12", features = ["json", "stream"] }
async-openai = "0.27"      # OpenAI-compatible API

# Plugin system
wasmtime = "25"            # WASM runtime
mlua = { version = "0.10", features = ["lua54"] }

# Blockchain
alloy = "0.4"              # Ethereum
solana-client = "2.0"

# Config
toml = "0.8"
serde = { version = "1", features = ["derive"] }

# IPC
tarpc = "0.34"

# Crypto
ring = "0.17"
argon2 = "0.5"
```

### UI Layer

Two options (decision in Phase 1):

**Option A: Native Rust UI**
- `iced`, `egui`, or custom `wgpu` UI
- Pros: Single language, high performance, small footprint
- Cons: Smaller ecosystem, slower development

**Option B: Web UI (Tauri v2)**
- React + TypeScript frontend, Rust backend
- Pros: Rich ecosystem, easier hiring, faster UI iteration
- Cons: Additional layer, larger bundle size

*Currently leaning toward Option B (Tauri v2) for faster time-to-market.*

### Build & Tooling

```
Rust: cargo, cargo-nextest, cargo-deny, cargo-audit
Frontend: pnpm, vite, biome (lint+format)
CI/CD: GitHub Actions
Cross-compile: cross-rs
Release: cargo-dist, Sigstore cosign
Docs: mdBook
```

---

## 11. Improvements Over Warp

| Feature | Warp | Futureminal | Notes |
|---------|------|------------|-------|
| Login required | ✅ (removed 2024) | ❌ Never | Full local |
| Open source | AGPLv3 (2026) | AGPLv3 + MIT | Open from day one |
| AI providers | Warp cloud + limited | Unlimited BYOK | Full freedom |
| Local AI | ❌ | ✅ Ollama etc. | Privacy-first |
| Plugin system | Limited | WASM + Lua | Full ecosystem |
| Blockchain | ❌ | ✅ Optional | Enterprise audit |
| Images in terminal | Limited | Full Kitty Protocol | From Kitty |
| Lua scripting | ❌ | ✅ | From WezTerm |
| Session persistence | ✅ | ✅ Enhanced | Native |
| Windows support | ✅ | 🔄 Phase 3 | On roadmap |
| SSH manager | Basic | Advanced + AI | Improved |
| Secret detection | Basic | ML + Regex | Enhanced |
| Plugin marketplace | ❌ | ✅ | New |
| Config as code | Partial | Full TOML | Improved |
| Public roadmap | ❌ | ✅ RFC process | Open governance |

---

*Last updated: 2026-06-04 | Futureminal v0.1.0-dev*
