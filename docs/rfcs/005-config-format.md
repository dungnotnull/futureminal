# ADR-005: Config Format — TOML with Schema Validation

## Status
Accepted (2026-06-06)

## Context
Futureminal requires a user-editable configuration format that balances readability, schema safety, and ecosystem familiarity. Options evaluated:

- **TOML** (human-friendly, Rust-native, used by Cargo)
- **YAML** (ubiquitous but error-prone)
- **KDL** (used by Zellij, modern but niche)
- **JSON** (machine-first, poor for comments)

## Decision
We will use **TOML** with optional schema validation.

## Rationale
- Excellent Rust ecosystem support (`toml` crate)
- Clear, readable, supports comments
- Familiar to Rust developers (Cargo, rustfmt)
- Easy to parse and validate against a schema

## Trade-offs
- Less ubiquitous than YAML among non-Rust developers
- Nested structures can become verbose

## Consequences
- Config files use `.toml` extension
- `futureminal-core` includes a config validation module using `toml` + `serde`
- GUI config editor will generate valid TOML
- Schema documented in `docs/config-schema.md`

## References
- [TOML Spec](https://toml.io)
- PROJECT-detail.md §4.7 Theme & Customization
