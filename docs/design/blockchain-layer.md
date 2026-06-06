# Blockchain Layer Design

## Overview

The blockchain layer (`futureminal-blockchain`) provides optional, enterprise-grade auditability features. **All blockchain features are OFF by default.**

## Architecture

```
futureminal-blockchain
    ├─► AuditLogger         — Writes hash-chained command logs
    ├─► CredentialVault     — Encrypted secrets with blockchain notarization
    ├─► ProvenanceTracker   — Script/config origin tracking
    └─► Adapters
        ├─► EthereumAdapter (EVM chains via Alloy)
        ├─► SolanaAdapter
        └─► LocalChainAdapter (private Anvil/Hardhat node)
```

## Immutable Command Audit Log

Each command is hashed and chained:

```
Block_N:
  command: "sudo systemctl restart nginx"
  timestamp: 1717490625
  working_dir: "/etc/nginx"
  exit_code: 0
  prev_hash: "0xabc..."
  hash: "0xdef..."
```

Batched anchoring to mainnet/L2 reduces gas costs.

## Encrypted Secrets Vault

- Secrets encrypted locally with AES-256-GCM
- Metadata notarized on-chain (creation timestamp, access log)
- Key derivation: Argon2id

## Supported Chains

| Adapter | RPC | Use Case |
|---------|-----|----------|
| local | http://localhost:8545 | Dev/test (free) |
| ethereum | user-configured | Production audit |
| solana | user-configured | Solana ecosystems |

## Key Files

- `crates/futureminal-blockchain/src/lib.rs` — Adapter trait and core logic
- `crates/futureminal-blockchain/src/audit.rs` — AuditLogger
- `crates/futureminal-blockchain/src/vault.rs` — CredentialVault
- `crates/futureminal-blockchain/src/adapters/` — Chain-specific adapters
