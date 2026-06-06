# AI Layer Design

## Overview

The AI layer (`futureminal-ai`) provides a privacy-first, multi-provider abstraction for AI capabilities in Futureminal.

## Architecture

```
User Input
    │
    ▼
futureminal-ai::Router
    ├─► LocalProvider (Ollama, LM Studio) — offline-capable
    ├─► CloudProvider
    │   ├─► Anthropic (Claude)
    │   ├─► OpenAI (GPT-4o, o3)
    │   ├─► Google (Gemini)
    │   ├─► Mistral / Groq / Together
    │   └─► OpenAI-compatible (custom endpoint)
    └─► AutoRouter (cost/latency/privacy-aware routing)
```

## Privacy Guardrails

All cloud-bound input passes through `futureminal-ai::sanitizer`:

- Strip PII (emails, IPs, paths)
- Replace secrets with `[REDACTED]`
- Command content NEVER sent unless user opts into "full context mode"
- Strict / Balanced / Performance modes configurable

## Local Audit Log

Every AI interaction is logged locally as a hashed record:

```json
{
  "timestamp": "2026-06-04T10:23:45Z",
  "provider": "anthropic",
  "model": "claude-sonnet-4-5",
  "prompt_hash": "sha256:abc...",
  "tokens_used": 1234,
  "response_time_ms": 890,
  "action_taken": "command_generated",
  "user_accepted": true
}
```

## Providers

See `config.toml.example` for full provider configuration.

## Key Files

- `crates/futureminal-ai/src/lib.rs` — Router and provider traits
- `crates/futureminal-ai/src/sanitizer.rs` — Privacy sanitization
- `crates/futureminal-ai/src/providers/` — Provider implementations
