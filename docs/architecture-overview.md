# Architecture Overview

## High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                     FUTUREMINAL                                 │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐  │
│  │                    UI Layer (Tauri v2)                    │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌────────┐  │  │
│  │  │ Block    │  │ AI Panel │  │ Plugin   │  │ Theme  │  │  │
│  │  │ Renderer │  │ Sidebar  │  │ Panels   │  │ Eng.   │  │  │
│  │  └──────────┘  └──────────┘  └──────────┘  └────────┘  │  │
│  └─────────────────────────────────────────────────────────┘  │
│                           │ IPC                                 │
│  ┌─────────────────────────────────────────────────────────┐  │
│  │                   Core Daemon                             │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐             │  │
│  │  │  PTY     │  │  Shell   │  │ Session  │             │  │
│  │  │ Manager  │  │ Parser   │  │ Manager  │             │  │
│  │  └──────────┘  └──────────┘  └──────────┘             │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐             │  │
│  │  │  AI      │  │ Plugin   │  │Blockchain│             │  │
│  │  │ Router   │  │ Host     │  │ Logger  │             │  │
│  │  └──────────┘  └──────────┘  └──────────┘             │  │
│  └─────────────────────────────────────────────────────────┘  │
│                           │                                     │
│  ┌──────────┐  ┌──────────────────┐  ┌────────────────────┐    │
│  │  GPU     │  │   AI Providers   │  │  Chain Adapters   │    │
│  │ Renderer │  │ (Local + Cloud)  │  │ (ETH/SOL/Local)   │    │
│  └──────────┘  └──────────────────┘  └────────────────────┘    │
└─────────────────────────────────────────────────────────────────┘
```

## Crate Responsibilities

| Crate | Purpose |
|-------|---------|
| `futureminal` | Binary entry point, feature composition |
| `futureminal-core` | PTY, shell integration, sessions, config |
| `futureminal-renderer` | wgpu GPU rendering, glyph atlas, text layout |
| `futureminal-ai` | Provider abstraction, privacy sanitizer, routing |
| `futureminal-blockchain` | Audit log, vault, provenance, chain adapters |
| `futureminal-plugin` | WASM/Lua host, sandbox, SDK |
| `futureminal-ipc` | tarpc-based daemon ↔ UI protocol |

## Data Flow

1. User types in UI (Tauri WebView)
2. Input sent via IPC to Core Daemon
3. PTY Manager forwards to shell
4. Shell output parsed and streamed back
5. Renderer draws glyphs to GPU surface
6. AI / Plugin / Blockchain hooks fire as configured

## Technology Decisions

See `docs/rfcs/` for Architecture Decision Records (ADRs).
