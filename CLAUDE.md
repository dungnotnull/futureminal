# CLAUDE.md — Futureminal AI Collaboration Guide

> This document guides Claude (and other AI assistants) on how to work effectively
> in the **Futureminal** project — a next-generation terminal forked from Warp.

---

## 1. Project Overview

**Futureminal** is a modern terminal emulator, forked from [Warp](https://github.com/warpdotdev/warp)
(AGPLv3/MIT dual-license), extended with:

- AI-native UX (multi-provider, bring-your-own-key)
- GPU-accelerated rendering (Rust + WebGPU/Metal/Vulkan)
- Blockchain-powered auditability for enterprise/security workflows
- Plugin ecosystem inspired by Kitty kittens and WezTerm Lua scripting
- Privacy-first, no mandatory login, fully local-capable

**Primary languages:** Rust (core, renderer, shell integration), TypeScript (plugin API, UI layer),
Lua (scripting/automation), Zig (under consideration for select replacement modules)

**License:** AGPLv3 (client) + MIT (UI framework / plugin SDK)

---

## 2. Repository Structure

```
futureminal/
├── crates/                    # Rust workspace
│   ├── futureminal-core/      # Shell integration, PTY, I/O
│   ├── futureminal-renderer/  # GPU rendering pipeline (wgpu)
│   ├── futureminal-ai/        # AI provider abstraction layer
│   ├── futureminal-blockchain/ # Audit log / chain integration
│   ├── futureminal-plugin/    # Plugin host (WASM sandbox)
│   └── futureminal-ipc/       # IPC bridge (daemon ↔ UI)
├── ui/                        # Frontend (React/TS or native Rust UI)
│   ├── src/
│   └── package.json
├── plugins/                   # Built-in plugins (written in Lua/WASM)
├── themes/                    # Theme definitions (.toml)
├── docs/                      # Documentation
├── scripts/                   # Dev tooling
├── .futureminal/              # Per-user config (ignored by git)
│   └── config.toml
├── CLAUDE.md                  # ← This file
├── PROJECT-detail.md
└── PROJECT-DEVELOPMENT-PHASES-TRACKING.md
```

---

## 3. Key Conventions

### 3.1 Code Principles

```toml
# Rust style
edition = "2021"
rustfmt = true
clippy = "warn"        # Never leave clippy errors unresolved
unsafe_code = "forbid" # In futureminal-core and futureminal-ai

# Logging
tracing = true         # Use the tracing crate — NEVER println! in production
log_level_default = "info"
```

- **Never use `unwrap()`** in production code — use `?` or explicit error handling
- **Async runtime:** `tokio` only (do not mix with `async-std`)
- **Error types:** Use `thiserror` for library errors, `anyhow` for application errors
- **Testing:** Every public function must have at least one unit test; integration tests go in `tests/`

### 3.2 Commit Convention

```
<type>(<scope>): <subject>

Types: feat | fix | refactor | perf | docs | test | chore | security
Scope: core | renderer | ai | blockchain | plugin | ui | ipc | config

Examples:
feat(ai): add Anthropic Claude provider with streaming support
fix(renderer): resolve GPU crash on M3 chip with 120Hz displays
perf(core): reduce PTY read latency by 40% via ring buffer
security(blockchain): enforce HMAC integrity on audit log entries
```

### 3.3 Branch Strategy

```
main          ← stable, protected, CI must pass
dev           ← integration branch
feat/*        ← feature branches (merge into dev)
fix/*         ← hotfix branches
release/v*    ← release preparation
```

---

## 4. Guidelines for Claude When Working With Code

### 4.1 When Asked to Write New Code

1. **Read context first** — ask for relevant files if not already in context
2. **Rust modules:** Always add a `#[cfg(test)]` block at the end of the file
3. **AI provider calls:** Always use the `futureminal-ai` abstraction — never call APIs directly
4. **Plugin API:** Every meaningful new feature should be exposed through the Plugin SDK
5. **Config changes:** Update `config.toml.example` and corresponding docs

### 4.2 When Reviewing / Debugging

- Prioritize finding the root cause before suggesting a fix
- For rendering bugs: always ask about GPU vendor, OS, and display resolution first
- For AI bugs: check provider, model, token limit, network timeout
- For blockchain bugs: check chain connectivity and node sync status

### 4.3 Things to NEVER Do

- ❌ Never commit API keys, private keys, or seed phrases into any file
- ❌ Never use `std::process::exit()` in library code
- ❌ Never call the AI API with raw user terminal content (privacy violation)
- ❌ Never store command history on a server without explicit user opt-in
- ❌ Never hardcode chain RPC endpoints — they must be configurable

---

## 5. AI Layer Architecture

```
User Input
    │
    ▼
futureminal-ai::Router
    ├── LocalProvider (Ollama, LM Studio) — offline-capable
    ├── CloudProvider
    │   ├── Anthropic (Claude)
    │   ├── OpenAI (GPT-4o, o3)
    │   ├── Google (Gemini)
    │   ├── Mistral / Groq / Together
    │   └── OpenAI-compatible (custom endpoint)
    └── AutoRouter (cost/latency/privacy-aware routing)

Privacy Rules (enforced in futureminal-ai::sanitizer):
  - Strip PII before sending to cloud
  - Command content is NEVER sent — only error messages + intent
  - Users may opt-in to "full context mode" for cloud AI
```

---

## 6. Blockchain Layer Architecture

```
futureminal-blockchain
    ├── AuditLogger         — Writes hash-chained command logs
    ├── CredentialVault     — Encrypted secrets with blockchain notarization
    ├── ProvenanceTracker   — Script/config origin tracking
    └── Adapters
        ├── EthereumAdapter (EVM chains)
        ├── SolanaAdapter
        └── LocalChainAdapter (private Anvil/Hardhat node)

All blockchain features are OFF by default.
Users must explicitly enable them in config.toml:
  [blockchain]
  enabled = false
  provider = "local"  # or "ethereum", "solana"
  rpc_url = ""
```

---

## 7. Plugin System

Plugins are written in **WASM** (any language that compiles to WASM)
or **Lua** (fast scripting, no compilation required).

```
Plugin capabilities (opt-in, declared in plugin.toml):
  - render_sidebar      # Render a left/right panel
  - intercept_output    # Process stdout/stderr before display
  - suggest_commands    # Add shell completions
  - custom_keybindings  # Bind keyboard shortcuts
  - ai_context_provider # Inject additional context into AI prompts
  - audit_hook          # Hook into the blockchain audit log

Security sandbox:
  - WASM plugins: fully sandboxed, no filesystem/network access by default
  - Lua plugins: restricted API, no shell exec without user permission
```

---

## 8. Dev Environment

```bash
# Requirements
rustup toolchain install stable   # Rust stable
cargo install cargo-watch          # Hot reload
cargo install cargo-nextest        # Faster test runner
node >= 20                         # For the UI layer
pnpm >= 9                          # Package manager

# Build
cargo build --workspace            # Build everything
cargo nextest run                  # Run all tests
cargo watch -x "build -p futureminal-core"  # Watch mode

# Run dev
cargo run -p futureminal -- --dev-mode

# Lint
cargo clippy --workspace -- -D warnings
cargo fmt --check
```

---

## 9. References & Inspiration

| Terminal | Key learnings |
|----------|--------------|
| **Warp** | Block-based output, AI workflows, agentic dev env |
| **Ghostty** | Native rendering, minimal config, GPU throughput |
| **Kitty** | Graphics protocol, kittens plugin model, remote control API |
| **WezTerm** | Lua scripting, WebGPU, remote mux, SSH domains |
| **Alacritty** | Minimal Rust core, config simplicity, memory efficiency |
| **Zellij** | WASM plugin architecture, layout system, multiplexer UX |

---

## 10. Contacts & Escalation

- **Architecture decisions:** Create an RFC in `docs/rfcs/` and tag `@core-team`
- **Security issues:** Send a private email — do NOT open a public issue
- **AI/Blockchain integration questions:** See `docs/design/ai-layer.md` and `docs/design/blockchain-layer.md`
- **Plugin API:** See `docs/plugin-sdk/`

---

*Last updated: 2026-06-04 | Futureminal v0.1.0-dev*
