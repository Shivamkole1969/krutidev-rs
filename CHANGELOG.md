# Changelog

## 0.1.0 (2026-12-06)

First release.

- `to_unicode`: Kruti Dev 010 text to Unicode Devanagari (NFC).
- `to_krutidev`: Unicode Devanagari to Kruti Dev 010 text.
- `looks_like_krutidev`: heuristic check for text that still needs converting.
- `krutidev` command-line tool: `to-unicode`, `to-krutidev`, `detect`.
- Marathi: ळ, ऑ / ॅ and the eyelash र; `to_krutidev` reads र् + zero-width joiner as ऱ्.
- No dependencies, no `unsafe`, minimum Rust 1.70.
