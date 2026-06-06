# ADR-006: Blockchain Adapter Architecture

## Status
Accepted (2026-06-06)

## Context
Futureminal offers optional blockchain integration for enterprise auditability. We need an architecture that supports multiple chains while remaining off by default.

## Decision
We will implement a **trait-based adapter pattern** with three initial adapters:

1. **LocalChainAdapter** — Anvil/Hardhat node for dev/test
2. **EthereumAdapter** — EVM L1/L2 via Alloy
3. **SolanaAdapter** — Solana mainnet/devnet

## Rationale
- Trait abstraction keeps core code chain-agnostic
- Local adapter enables zero-cost dev/testing
- Ethereum adapter covers majority of enterprise use cases
- Solana adapter expands market reach

## Trade-offs
- Each adapter adds compile-time dependencies
- Blockchain features increase binary size even when disabled (feature-gated)

## Consequences
- `futureminal-blockchain` defines `ChainAdapter` trait
- Each adapter is a submodule implementing the trait
- All blockchain features gated behind `blockchain` Cargo feature
- Config selects adapter at runtime

## References
- [Alloy Documentation](https://alloy.rs)
- PROJECT-detail.md §6 Blockchain Integration
