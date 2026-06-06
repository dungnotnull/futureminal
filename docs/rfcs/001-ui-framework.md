# ADR-001: UI Framework — Tauri v2

## Status
Accepted (2026-06-06)

## Context
Futureminal needs a UI layer for window management, menus, settings panels, and theme rendering. Two primary options were evaluated:

- **Option A: Native Rust UI** (iced, egui, or custom wgpu UI)
- **Option B: Web UI via Tauri v2** (React/TS frontend, Rust backend)

## Decision
We will use **Tauri v2** (Option B) for the UI layer.

## Rationale
- Faster time-to-market with a rich web ecosystem
- Easier to hire frontend engineers
- Rust backend retains performance on the hot path
- Access to native APIs via Tauri plugins
- Cross-platform windowing solved out of the box

## Trade-offs
- Larger bundle size than pure native
- Additional abstraction layer
- Requires Node.js toolchain for UI development

## Consequences
- `ui/` directory will be a React/TypeScript Vite app
- Tauri configuration in `src-tauri/`
- GPU rendering crate (`futureminal-renderer`) remains Rust-native, embedded as a Tauri custom command / WebView overlay

## References
- [Tauri v2 Documentation](https://v2.tauri.app)
- PROJECT-detail.md §10 Tech Stack
