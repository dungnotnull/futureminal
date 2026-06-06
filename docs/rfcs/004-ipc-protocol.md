# ADR-004: IPC Protocol — tarpc

## Status
Accepted (2026-06-06)

## Context
The Futureminal architecture separates Core Daemon from UI Layer via IPC. Two approaches were evaluated:

- **tarpc** (RPC framework over async transports)
- **Custom protocol** over UNIX domain sockets / named pipes

## Decision
We will use **tarpc** for the IPC protocol.

## Rationale
- Async-native, integrates with tokio
- Type-safe RPC definitions via macros
- Transport-agnostic (TCP, UNIX sockets, named pipes)
- Reduces boilerplate vs custom protocol

## Trade-offs
- Additional dependency
- Less control over wire format than a custom protocol

## Consequences
- `futureminal-ipc` crate defines tarpc service traits
- Supports UNIX domain sockets (macOS/Linux) and named pipes (Windows)
- All daemon-to-UI messages are typed RPC calls

## References
- [tarpc GitHub](https://github.com/google/tarpc)
- PROJECT-detail.md §3.1 Core Daemon
