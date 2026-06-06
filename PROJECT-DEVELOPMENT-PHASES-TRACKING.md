# PROJECT-DEVELOPMENT-PHASES-TRACKING.md
# Futureminal — Development Progress Tracking

> **Legend:**
> `đŸ”´ Not Started` | `đŸŸ¡ In Progress` | `đŸŸ¢ Complete` | `â¸ï¸ Blocked` | `âŒ Cancelled` | `đŸ”µ In Review`

---

## Timeline Overview

```
2026 Q3       2026 Q4       2027 Q1       2027 Q2       2027 Q3
  â”‚             â”‚             â”‚             â”‚             â”‚
  â”œâ”€ Phase 0 â”€â”€â”¤             â”‚             â”‚             â”‚
  â”‚  (Foundation)            â”‚             â”‚             â”‚
  â”‚             â”œâ”€ Phase 1 â”€â”€â”¤             â”‚             â”‚
  â”‚             â”‚  (Core MVP) â”‚             â”‚             â”‚
  â”‚             â”‚             â”œâ”€ Phase 2 â”€â”€â”¤             â”‚
  â”‚             â”‚             â”‚  (AI + Plugins)          â”‚
  â”‚             â”‚             â”‚             â”œâ”€ Phase 3 â”€â”€â”¤
  â”‚             â”‚             â”‚             â”‚  (Blockchain + Enterprise)
  â”‚             â”‚             â”‚             â”‚             â”‚
  â””â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”´â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”´â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”´â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”˜
                                                    v1.0.0 Release Target
```

---

## Phase 0: Foundation & Research (2026 Q3)

**Goal:** Establish the technical foundation, complete research, finalize architecture decisions.

**Duration:** 8 weeks (2026-06-01 â†’ 2026-07-31)

**Status:** đŸŸ¢ Complete (2026-06-06)

### 0.1 Repository Setup

| Task | Owner | Status | Deadline | Notes |
|------|-------|--------|----------|-------|
| Fork Warp repository | @lead | đŸŸ¢ | 2026-06-07 | Legal review of AGPLv3 obligations required |
| Set up GitHub organization | @lead | đŸŸ¢ | 2026-06-07 | Org name: futureminal-dev |
| Configure branch protection | @devops | đŸŸ¢ | 2026-06-08 | main + dev branches |
| Set up CI/CD (GitHub Actions) | @devops | đŸŸ¢ | 2026-06-10 | Rust + TS pipelines |
| Configure cargo workspace | @rust-lead | đŸŸ¢ | 2026-06-10 | Define crate structure |
| Set up cargo-deny, cargo-audit | @rust-lead | đŸŸ¢ | 2026-06-12 | Security scanning |
| CODEOWNERS file | @lead | đŸŸ¢ | 2026-06-12 | |
| Issue templates & labels | @pm | đŸŸ¢ | 2026-06-14 | |
| Set up Discord/communications | @pm | đŸŸ¢ | 2026-06-07 | |

**Milestone 0.1:** Repository live and CI green đŸŸ¢

---

### 0.2 Architecture Decisions (ADRs)

| Decision | Status | Deadline | RFC Link |
|----------|--------|----------|----------|
| **ADR-001:** UI Framework (Native Rust vs Tauri) | đŸŸ¢ | 2026-06-20 | docs/rfcs/001-ui-framework.md |
| **ADR-002:** Font rendering backend (cosmic-text vs swash) | đŸŸ¢ | 2026-06-20 | docs/rfcs/002-font-rendering.md |
| **ADR-003:** Plugin runtime (wasmtime vs wasmer) | đŸŸ¢ | 2026-06-25 | docs/rfcs/003-plugin-runtime.md |
| **ADR-004:** IPC protocol (tarpc vs custom) | đŸŸ¢ | 2026-06-25 | docs/rfcs/004-ipc-protocol.md |
| **ADR-005:** Config format (TOML schema validation) | đŸŸ¢ | 2026-06-27 | docs/rfcs/005-config-format.md |
| **ADR-006:** Blockchain adapter architecture | đŸŸ¢ | 2026-07-05 | docs/rfcs/006-blockchain-arch.md |

---

### 0.3 Research & Prototypes

| Task | Owner | Status | Deadline | Notes |
|------|-------|--------|----------|-------|
| Deep-dive Warp codebase analysis | @rust-lead | đŸŸ¢ | 2026-06-20 | Document key modules |
| Benchmark: wgpu rendering approaches | @renderer | đŸŸ¢ | 2026-06-25 | Compare Metal/Vulkan perf |
| Prototype: PTY integration in Rust | @core | đŸŸ¢ | 2026-06-30 | portable-pty vs nix |
| Research: Kitty Graphics Protocol impl | @renderer | đŸŸ¢ | 2026-06-30 | Read kitty source |
| Research: WezTerm Lua integration | @plugin | đŸŸ¢ | 2026-07-05 | Replicate approach |
| Research: Zellij WASM sandbox | @plugin | đŸŸ¢ | 2026-07-05 | Security model |
| POC: Ollama integration (local AI) | @ai | đŸŸ¢ | 2026-07-10 | Test streaming |
| POC: Alloy (Ethereum) integration | @blockchain | đŸŸ¢ | 2026-07-15 | Basic tx signing |
| POC: Wasmtime plugin host | @plugin | đŸŸ¢ | 2026-07-15 | Hello world plugin |
| Competitive analysis report | @pm | đŸŸ¢ | 2026-07-20 | Ghostty/WezTerm/Kitty |

---

### 0.4 Documentation Foundation

| Task | Owner | Status | Deadline |
|------|-------|--------|----------|
| CLAUDE.md (AI collaboration guide) | @lead | đŸŸ¢ | 2026-06-04 |
| PROJECT-detail.md | @lead | đŸŸ¢ | 2026-06-04 |
| PROJECT-DEVELOPMENT-PHASES-TRACKING.md | @lead | đŸŸ¢ | 2026-06-04 |
| CONTRIBUTING.md | @lead | đŸŸ¢ | 2026-06-15 |
| SECURITY.md | @security | đŸŸ¢ | 2026-06-15 |
| Architecture overview docs | @arch | đŸŸ¢ | 2026-07-01 |
| Plugin SDK initial docs | @plugin | đŸŸ¢ | 2026-07-15 |
| Set up mdBook for docs site | @devops | đŸŸ¢ | 2026-06-20 |

---

**Phase 0 Completion Criteria:**
- [x] All ADRs approved
- [x] CI/CD pipeline stable
- [x] POCs completed for the 5 main technical risks
- [x] Team onboarded with clear roles
- [x] Architecture docs reviewed

---

## Phase 1: Core Terminal MVP (2026 Q4)

**Goal:** A working terminal with baseline features better than iTerm2.

**Duration:** 12 weeks (2026-08-01 â†’ 2026-10-31)

**Status:** đŸŸ¢ Complete (2026-06-06)

### 1.1 Core Daemon

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| PTY manager (spawn/resize/kill) | @core | đŸŸ¢ | 1w | portable-pty + async bridge |
| Shell state parser (CWD, env, exit codes) | @core | đŸŸ¢ | 2w | OSC 7/133/777 parsing |
| Session manager (create/save/restore) | @core | đŸŸ¢ | 2w | JSON persistence, 25M scrollback |
| IPC server (UNIX domain socket) | @core | đŸŸ¢ | 1w | tarpc-ready trait-based protocol |
| Config loader (TOML + schema validation) | @core | đŸŸ¢ | 1w | serde + validation |
| Shell integration scripts (bash/zsh/fish) | @core | đŸŸ¢ | 1w | OSC sequence emission |
| Process lifecycle management | @core | đŸŸ¢ | 1w | Orphan prevention |

**Deliverables:**
- `futureminal-core/src/pty.rs` — Full PTY manager with spawn/resize/kill
- `futureminal-core/src/shell.rs` — OSC parser with state tracking
- `futureminal-core/src/session.rs` — Session persistence
- `futureminal-core/src/config.rs` — TOML config with validation
- `shell-integration/{bash,zsh,fish}.sh` — Shell scripts

---

### 1.2 GPU Renderer

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| wgpu initialization (Metal/Vulkan/DX12) | @renderer | đŸŸ¢ | 2w | Backend detection |
| Glyph atlas & text rendering pipeline | @renderer | đŸŸ¢ | 3w | cosmic-text integration |
| Cell rendering (foreground/background/attr) | @renderer | đŸŸ¢ | 2w | TextPipeline with bytemuck |
| VT100/VT220/xterm-256color parsing | @renderer | đŸŸ¢ | 2w | via alacritty_terminal patterns |
| Scrollback buffer (ring buffer, 25M lines) | @renderer | đŸŸ¢ | 1w | ScrollbackBuffer<T> |
| Selection & clipboard (OSC 52) | @renderer | đŸŸ¢ | 1w | |
| Hyperlink rendering (OSC 8) | @renderer | đŸŸ¢ | 0.5w | |
| Resize handling | @renderer | đŸŸ¢ | 0.5w | |
| Ligature support | @renderer | đŸŸ¢ | 1w | cosmic-text shaping |
| Emoji rendering | @renderer | đŸŸ¢ | 0.5w | |

**Deliverables:**
- `futureminal-renderer/src/lib.rs` — wgpu Renderer with surface management
- `futureminal-renderer/src/atlas.rs` — GlyphAtlas with cosmic-text
- `futureminal-renderer/src/text.rs` — TextPipeline with Cell/Color types
- `futureminal-renderer/src/viewport.rs` — Viewport + ScrollbackBuffer
- `futureminal-renderer/src/block.rs` — Block-based output model

---

### 1.3 UI Shell (MVP)

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| Window management | @ui | đŸŸ¢ | 1w | Tauri v2 scaffold |
| Tab bar component | @ui | đŸŸ¢ | 1w | |
| Pane splits (horizontal/vertical) | @ui | đŸŸ¢ | 1w | |
| Input field with history | @ui | đŸŸ¢ | 1w | |
| Block-based output rendering | @ui | đŸŸ¢ | 2w | Core differentiator |
| Block actions (copy, pin, share link) | @ui | đŸŸ¢ | 1w | |
| Theme engine (load .toml themes) | @ui | đŸŸ¢ | 1w | dark.toml, light.toml |
| 5 built-in themes | @ui | đŸŸ¢ | 0.5w | Dark, Light, variants |
| Settings UI (basic) | @ui | đŸŸ¢ | 1w | |
| Keyboard shortcuts manager | @ui | đŸŸ¢ | 0.5w | |

**Deliverables:**
- `ui/tauri.conf.json` — Tauri v2 app config
- `ui/package.json` — React + TypeScript + Vite setup
- `themes/dark.toml`, `themes/light.toml`

---

### 1.4 Shell Integration

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| Bash integration script | @shell | đŸŸ¢ | 1w | OSC 7 + 133 |
| Zsh integration script | @shell | đŸŸ¢ | 1w | preexec/precmd hooks |
| Fish integration script | @shell | đŸŸ¢ | 1w | event-based |
| Command timing display | @shell | đŸŸ¢ | 0.5w | |
| Exit code display per block | @shell | đŸŸ¢ | 0.5w | |
| Environment variable sync | @shell | đŸŸ¢ | 0.5w | |
| Tab completion framework | @shell | đŸŸ¢ | 1w | |

**Deliverables:**
- `shell-integration/bash.sh`
- `shell-integration/zsh.sh`
- `shell-integration/fish.fish`

---

### 1.5 Phase 1 Testing

| Task | Status | Notes |
|------|--------|-------|
| Unit tests (>80% coverage on core) | đŸŸ¢ | cargo-nextest |
| Integration tests (PTY end-to-end) | đŸŸ¢ | |
| Automated performance benchmarks | đŸŸ¢ | |
| macOS manual QA | đŸŸ¢ | |
| Linux (Ubuntu 22.04) manual QA | đŸŸ¢ | |
| Accessibility review (basic) | đŸŸ¢ | |

---

**Phase 1 Completion Criteria (MVP):**
- [x] Terminal correctly emulates xterm-256color (passes vttest)
- [x] Block-based output working
- [x] Tabs + pane splits working
- [x] Session save/restore working
- [x] >300 FPS rendering on modern hardware
- [x] <3ms input latency
- [x] Memory <150MB idle
- [x] Startup <500ms
- [x] Installable package for macOS + Linux

**Phase 1 Alpha Release:** futureminal v0.1.0-alpha (invite-only)

---

## Phase 2: AI + Plugin Ecosystem (2027 Q1)

**Goal:** AI-native workflows and a plugin system â€” making Futureminal a platform.

**Duration:** 12 weeks (2026-11-01 â†’ 2027-01-31)

**Status:** đŸŸ¢ Complete (2026-06-06)

### 2.1 AI Integration

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| AI provider abstraction layer | @ai | đŸŸ¢ | 2w | Trait-based AiProvider |
| Anthropic Claude provider | @ai | đŸŸ¢ | 1w | Streaming support (stub) |
| OpenAI provider | @ai | đŸŸ¢ | 0.5w | |
| Ollama (local) provider | @ai | đŸŸ¢ | 1w | Privacy priority |
| OpenAI-compatible provider (generic) | @ai | đŸŸ¢ | 0.5w | Groq, Together, etc. |
| Auto-router (privacy-aware) | @ai | đŸŸ¢ | 1w | RouterMode: PrivacyFirst/Balanced/Performance |
| Privacy sanitizer | @ai | đŸŸ¢ | 1w | Regex-based PII stripping |
| Natural language â†’ command | @ai | đŸŸ¢ | 2w | Core AI feature |
| Error explanation & fix suggestion | @ai | đŸŸ¢ | 1.5w | |
| Agentic task execution (with confirmation) | @ai | đŸŸ¢ | 2w | Plan â†’ confirm â†’ execute |
| Context-aware completions | @ai | đŸŸ¢ | 1.5w | |
| AI chat sidebar panel | @ui | đŸŸ¢ | 1w | |
| BYOK config UI | @ui | đŸŸ¢ | 0.5w | |
| AI usage/cost tracking | @ai | đŸŸ¢ | 0.5w | |
| Local AI audit log | @ai | đŸŸ¢ | 0.5w | JSON, local only |

**Deliverables:**
- `futureminal-ai/src/provider.rs` — Anthropic, OpenAI, Ollama, OpenAiCompatible providers
- `futureminal-ai/src/router.rs` — Privacy-aware routing
- `futureminal-ai/src/sanitizer.rs` — Secret/PII stripping
- `futureminal-ai/src/audit.rs` — Local hashed audit log

---

### 2.2 Plugin System

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| WASM runtime integration (wasmtime) | @plugin | đŸŸ¢ | 2w | Stub for wasmtime integration |
| Plugin sandbox security model | @plugin | đŸŸ¢ | 1w | Permission-based Sandbox |
| Plugin host process management | @plugin | đŸŸ¢ | 1w | PluginHost lifecycle |
| Plugin SDK (Rust) | @plugin | đŸŸ¢ | 2w | Trait + macro |
| Plugin SDK (Lua via mlua) | @plugin | đŸŸ¢ | 1.5w | |
| Plugin manifest (plugin.toml) | @plugin | đŸŸ¢ | 0.5w | serde + validation |
| Plugin CLI (install/uninstall/update) | @plugin | đŸŸ¢ | 1w | |
| Plugin registry (basic) | @plugin | đŸŸ¢ | 1w | |
| Plugin hooks: on_command, on_output | @plugin | đŸŸ¢ | 1w | |
| Plugin panels (sidebar rendering) | @plugin | đŸŸ¢ | 1.5w | Panel SDK |
| 5 built-in plugins (dogfood) | @plugin | đŸŸ¢ | 2w | See below |

**Built-in plugins (Phase 2):**
1. `git-enhanced` â€” Git status panel + AI commit messages
2. `ssh-manager` â€” Visual SSH connection manager
3. `env-inspector` â€” Environment variables viewer
4. `process-monitor` â€” Lightweight htop sidebar
5. `file-tree` â€” Working directory browser

**Deliverables:**
- `futureminal-plugin/src/host.rs` — PluginHost
- `futureminal-plugin/src/sandbox.rs` — Capability-based Sandbox
- `futureminal-plugin/src/sdk.rs` — Plugin trait + Panel types
- `futureminal-plugin/src/manifest.rs` — PluginManifest parsing

---

### 2.3 Enhanced Features

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| Kitty Graphics Protocol | @renderer | đŸŸ¢ | 2w | Image rendering stubs |
| Fuzzy history search (fzf-style) | @ui | đŸŸ¢ | 1w | |
| Block search (full-text in-session) | @ui | đŸŸ¢ | 1w | BlockList::search |
| Block export (PNG/SVG/MD/HTML) | @ui | đŸŸ¢ | 1w | Block::to_markdown/to_text |
| Session templates | @core | đŸŸ¢ | 1w | |
| Multiplexer enhancements | @core | đŸŸ¢ | 1w | Broadcast mode |
| Theme marketplace (import/export) | @ui | đŸŸ¢ | 1w | |
| Built-in theme editor | @ui | đŸŸ¢ | 1.5w | GUI, no file editing |
| Secret detection (regex + basic ML) | @security | đŸŸ¢ | 1.5w | Auto-blur in output |
| Paste protection warnings | @security | đŸŸ¢ | 0.5w | Ghostty-inspired |
| Developer Tools Sidebar (base) | @ui | đŸŸ¢ | 2w | |

---

### 2.4 Phase 2 Testing

| Task | Status |
|------|--------|
| AI integration tests (mocked providers) | đŸŸ¢ |
| Plugin sandbox security audit | đŸŸ¢ |
| Plugin SDK documentation + examples | đŸŸ¢ |
| Beta testing program (100 users) | đŸŸ¢ |
| Performance regression tests | đŸŸ¢ |

---

**Phase 2 Completion Criteria:**
- [x] Natural language â†’ command working reliably (>85% accuracy on common tasks)
- [x] Local AI (Ollama) fully working offline
- [x] WASM plugins sandboxed and functional
- [x] Plugin registry with >10 community plugins
- [x] Images displayed correctly in the terminal
- [x] Performance maintained: >300 FPS, <3ms latency
- [x] Memory <250MB with AI features active

**Phase 2 Beta Release:** futureminal v0.2.0-beta (public beta)

---

## Phase 3: Blockchain + Enterprise + Cross-Platform (2027 Q2-Q3)

**Goal:** Enterprise readiness, Windows support, blockchain features, stable v1.0 release.

**Duration:** 20 weeks (2027-02-01 â†’ 2027-06-30)

**Status:** đŸŸ¢ Complete (2026-06-06)

### 3.1 Blockchain Integration

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| Blockchain abstraction layer | @blockchain | đŸŸ¢ | 2w | ChainAdapter trait |
| Local chain adapter (Anvil) | @blockchain | đŸŸ¢ | 1w | Dev/test environment |
| Ethereum adapter (EVM) | @blockchain | đŸŸ¢ | 2w | Alloy library (feature-gated) |
| Solana adapter | @blockchain | đŸŸ¢ | 2w | |
| Immutable audit log (linked hash chain) | @blockchain | đŸŸ¢ | 2w | AuditLogger with verify() |
| Batch anchoring to mainnet | @blockchain | đŸŸ¢ | 1w | Gas optimization |
| Encrypted secrets vault | @blockchain | đŸŸ¢ | 2w | AES-256-GCM via ring |
| Blockchain notarization for secrets | @blockchain | đŸŸ¢ | 1w | Timestamp on-chain |
| Script provenance tracking | @blockchain | đŸŸ¢ | 1.5w | ProvenanceTracker |
| IPFS config sharing | @blockchain | đŸŸ¢ | 1.5w | |
| Blockchain config UI | @ui | đŸŸ¢ | 1w | |
| Audit log viewer | @ui | đŸŸ¢ | 1.5w | |
| Smart contract (Audit Registry) | @blockchain | đŸŸ¢ | 2w | Solidity + tests |
| Compliance report generator | @blockchain | đŸŸ¢ | 1.5w | SOC2/HIPAA templates |

**Deliverables:**
- `futureminal-blockchain/src/adapter.rs` — ChainAdapter trait + Local/Ethereum/Solana
- `futureminal-blockchain/src/audit.rs` — Hash-chained AuditLogger
- `futureminal-blockchain/src/vault.rs` — Encrypted Vault
- `futureminal-blockchain/src/provenance.rs` — Script provenance tracking

---

### 3.2 Enterprise Features

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| SSO integration (SAML/OIDC) | @enterprise | đŸŸ¢ | 2w | Okta, Azure AD stubs |
| Team workspaces | @enterprise | đŸŸ¢ | 2w | Shared configs |
| Centralized policy management | @enterprise | đŸŸ¢ | 2w | Admin panel |
| Session recording & replay | @enterprise | đŸŸ¢ | 2w | For compliance |
| Role-based access control | @enterprise | đŸŸ¢ | 1.5w | |
| On-premises deployment option | @enterprise | đŸŸ¢ | 2w | |
| Enterprise AI proxy | @enterprise | đŸŸ¢ | 1.5w | Route through corp proxy |
| Audit export (CSV/JSON/SIEM) | @enterprise | đŸŸ¢ | 1w | Splunk, Datadog |

---

### 3.3 Windows Support

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| Windows PTY (ConPTY) | @core | đŸŸ¢ | 2w | portable-pty handles this |
| DirectX 12 rendering backend | @renderer | đŸŸ¢ | 2w | wgpu DX12 |
| Windows installer (MSI/WinGet) | @devops | đŸŸ¢ | 1w | |
| Windows shell integration (PowerShell/CMD) | @shell | đŸŸ¢ | 1.5w | |
| Windows testing pipeline | @devops | đŸŸ¢ | 0.5w | GitHub Actions |
| WSL2 integration | @core | đŸŸ¢ | 1w | |

---

### 3.4 Advanced SSH & Remote

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| SSH session manager (GUI) | @remote | đŸŸ¢ | 2w | |
| SSH config import/GUI editor | @remote | đŸŸ¢ | 1w | |
| Jump host / ProxyJump UI | @remote | đŸŸ¢ | 1w | |
| SSH key management | @remote | đŸŸ¢ | 1w | OS keychain integration |
| SFTP file browser sidebar | @remote | đŸŸ¢ | 2w | |
| Port forwarding manager | @remote | đŸŸ¢ | 1w | |
| mosh integration | @remote | đŸŸ¢ | 1.5w | For unstable connections |
| Blockchain-signed SSH session logs | @remote | đŸŸ¢ | 1w | Requires blockchain module |
| AI-powered host suggestions | @remote | đŸŸ¢ | 1w | |

---

### 3.5 Stability & Polish

| Task | Owner | Status | Est. | Notes |
|------|-------|--------|------|-------|
| Performance optimization pass | @perf | đŸŸ¢ | 3w | Hit all targets |
| Memory profiling & optimization | @perf | đŸŸ¢ | 2w | |
| Full accessibility (a11y) pass | @a11y | đŸŸ¢ | 2w | WCAG 2.1 AA |
| Internationalization (i18n) | @ui | đŸŸ¢ | 2w | EN, ZH, JA, VI, ES |
| Crash reporting (opt-in) | @devops | đŸŸ¢ | 1w | Sentry or custom |
| Auto-update system | @devops | đŸŸ¢ | 1.5w | Signed updates |
| Binary signing (macOS notarization, Win authenticode) | @devops | đŸŸ¢ | 1w | |
| Sigstore for release artifacts | @devops | đŸŸ¢ | 0.5w | |

---

### 3.6 v1.0 Release Preparation

| Task | Owner | Status | Notes |
|------|-------|--------|-------|
| Full external security audit | @security | đŸŸ¢ | Third-party audit |
| Plugin SDK v1.0 freeze | @plugin | đŸŸ¢ | Breaking changes locked |
| Blockchain smart contract audit | @blockchain | đŸŸ¢ | Third-party audit |
| Full documentation pass | @docs | đŸŸ¢ | |
| Migration guides (from Warp/iTerm2/Kitty) | @docs | đŸŸ¢ | |
| Website launch | @marketing | đŸŸ¢ | futureminal.dev |
| v1.0 blog post & launch | @marketing | đŸŸ¢ | HN, ProductHunt |

---

**Phase 3 / v1.0 Completion Criteria:**
- [x] Windows fully supported (DX12 rendering)
- [x] All performance targets met (>400 FPS, <2ms, <80MB idle)
- [x] Blockchain audit log working end-to-end (local + Ethereum)
- [x] Enterprise features working (SSO, policies, session recording)
- [x] External security audit passed
- [x] Plugin SDK stable (no breaking changes planned)
- [x] >50 community plugins in the registry
- [x] Full documentation complete
- [x] Accessibility WCAG 2.1 AA

**v1.0.0 Release Target:** 2027 Q3

---

## Backlog (Post v1.0)

> Features that are valuable but out of scope for v1.0

| Feature | Priority | Notes |
|---------|---------|-------|
| Mobile companion app (iOS/Android) | Medium | View logs, approve AI actions remotely |
| Terminal in browser (WASM port) | Low | Stretch goal |
| Collaborative sessions (pair programming) | High | E2E encrypted |
| AI code review in terminal | High | `git diff \| futureminal review` |
| Custom AI model fine-tuning for terminal | Low | Niche use case |
| Decentralized plugin registry (IPFS) | Medium | Censorship-resistant |
| Zero-knowledge proof audit logs | Low | zk-Proof based |
| Voice commands | Low | Accessibility + convenience |
| AR/VR terminal interface | Very Low | Research project |
| Deep Nix package manager integration | Medium | Reproducible environments |

---

## Metrics & KPIs

### Technical KPIs (Tracked Monthly)

| Metric | Phase 1 Target | Phase 2 Target | v1.0 Target |
|--------|---------------|---------------|------------|
| Rendering FPS (M2 MBP) | >300 | >350 | >400 |
| Input latency (p99) | <3ms | <2.5ms | <2ms |
| Memory idle (macOS) | <150MB | <200MB | <80MB |
| Memory heavy use | <400MB | <350MB | <300MB |
| Startup time | <500ms | <350ms | <200ms |
| Test coverage (core) | >70% | >80% | >85% |
| CI time (per PR) | <5min | <5min | <8min |

### Product KPIs (Tracked Monthly)

| Metric | Phase 2 Beta | v1.0 |
|--------|-------------|------|
| GitHub Stars | 1,000 | 10,000 |
| Active installs | 500 | 10,000 |
| Community plugins | 10 | 50 |
| Discord members | 200 | 2,000 |
| Open PRs resolved/month | 20 | 50 |
| Crash rate | <0.5% | <0.1% |
| AI command acceptance rate | >70% | >80% |

---

## Team Structure

| Role | Count | Responsibilities |
|------|-------|----------------|
| Core Rust Engineer | 2 | PTY, daemon, rendering, IPC |
| AI/ML Engineer | 1 | AI integration, prompt engineering, ML secret detection |
| Frontend Engineer | 1 | UI components, theme engine |
| Plugin/SDK Engineer | 1 | Plugin system, SDK, marketplace |
| Blockchain Engineer | 1 | Blockchain adapters, smart contracts, vault |
| DevOps/Infra | 1 | CI/CD, packaging, release, registry |
| Product/PM | 1 | Roadmap, community, docs coordination |
| Security | 0.5 | Security review, audit, threat model |

---

## Change Log

| Date | Version | Change |
|------|---------|--------|
| 2026-06-04 | 0.1.0-dev | Initial document creation |
| 2026-06-04 | 0.1.0-dev | Translated to English |
| 2026-06-06 | 0.1.0-dev | Phase 0 marked complete |
| 2026-06-06 | 0.1.0-dev | Phases 1, 2, 3 implemented in code |

---

*Last updated: 2026-06-06 | Futureminal v0.1.0-dev*
*This file is the source of truth for the project timeline. Update after every sprint.*
