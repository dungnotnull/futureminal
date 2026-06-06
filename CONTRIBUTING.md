# Contributing to Futureminal

Thank you for your interest in contributing to Futureminal! This document provides guidelines for contributing to the project.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/futureminal.git`
3. Install dependencies (see CLAUDE.md §8 Dev Environment)
4. Create a branch: `git checkout -b feat/your-feature-name`

## Development Workflow

- `main` is stable and protected
- `dev` is the integration branch
- Feature branches merge into `dev`

## Commit Convention

```
<type>(<scope>): <subject>

Types: feat | fix | refactor | perf | docs | test | chore | security
Scope: core | renderer | ai | blockchain | plugin | ui | ipc | config
```

## Code Standards

- Rust edition 2021
- `cargo clippy --workspace -- -D warnings` must pass
- `cargo fmt --check` must pass
- Every public function needs a unit test
- Never use `unwrap()` in production code

## Testing

```bash
cargo nextest run          # Run all tests
cargo clippy --workspace   # Lint
cargo fmt --check          # Format check
```

## Pull Request Process

1. Ensure CI passes
2. Update documentation if needed
3. Request review from CODEOWNERS
4. Address review feedback
5. Squash and merge via maintainer

## Security

See SECURITY.md for vulnerability reporting.

## Questions?

Open a Discussion or reach out on Discord.
