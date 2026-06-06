# ADR-003: Plugin Runtime — Wasmtime

## Status
Accepted (2026-06-06)

## Context
Futureminal requires a secure, sandboxed plugin system supporting multiple languages. Two WASM runtimes were evaluated:

- **Wasmtime** (Bytecode Alliance, Rust-native)
- **Wasmer** ( broader language bindings)

## Decision
We will use **Wasmtime** as the plugin runtime.

## Rationale
- Rust-native, integrates cleanly with the workspace
- Mature WASI support for capability-based security
- Active development by Bytecode Alliance
- Strong sandboxing guarantees

## Trade-offs
- Slightly larger initial binary size
- WASI preview differences require attention

## Consequences
- `futureminal-plugin` crate wraps wasmtime
- Plugin SDK compiles to `wasm32-wasi` target
- Permission model enforced at runtime via WASI capabilities

## References
- [Wasmtime Documentation](https://docs.wasmtime.dev)
- PROJECT-detail.md §7 Plugin System
