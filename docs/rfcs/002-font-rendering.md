# ADR-002: Font Rendering Backend — cosmic-text

## Status
Accepted (2026-06-06)

## Context
The terminal requires advanced text rendering: Unicode shaping, ligatures, emoji, variable fonts, and fast glyph atlas caching. Two primary Rust libraries were evaluated:

- **cosmic-text** (System76, Pop!_OS)
- **swash** (by dfrg, used in egui/femtovg)

## Decision
We will use **cosmic-text** as the font rendering backend.

## Rationale
- Built-in advanced text layout (line wrapping, bi-directional text)
- Excellent ligature and emoji support
- Active maintenance and cosmic ecosystem alignment
- Good integration with wgpu via glyph atlas

## Trade-offs
- Slightly larger dependency tree than swash
- API still evolving

## Consequences
- `futureminal-renderer` depends on `cosmic-text`
- Font fallback chain configured via cosmic-text FontSystem
- Emoji rendering handled by built-in emoji fonts

## References
- [cosmic-text GitHub](https://github.com/pop-os/cosmic-text)
- PROJECT-detail.md §8 Performance Targets
