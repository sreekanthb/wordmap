# Task

Rebuild the WordMap handoff around a Rust backend and vanilla-JavaScript UI.

# What changed

- Selected Rust + Axum + Tokio for the server.
- Selected SQLite + rusqlite for persistence.
- Explicitly prohibited frontend frameworks and Node.js runtime requirements.
- Defined a search-first home page.
- Defined the word page as the sole primary semantic-navigation surface.
- Search box is centered/prominent on home and moves/remains at the top on word pages.
- Added API, frontend and architecture specifications.
- Preserved the semantic invariant: sense → category → inherited directions → relative position → neighbors.
- Kept WordNet-compatible source data as the lexical skeleton.

# Decisions

- Use sense-level semantics rather than raw word-level semantics.
- Prefer relative semantic ordering over arbitrary numeric scores.
- Keep generated semantic enrichment disposable and source lexical data stable.
- Build deterministic fixtures before corpus-wide AI generation.
- No `backlog.md`.

# Files changed

All handoff files were recreated for the Rust implementation.

# Validation performed

Documentation cross-checked for Rust/vanilla-JS consistency and for preservation of the WordMap interaction model.

# Known issues

- Exact WordNet/OEWN ingestion format is intentionally not locked yet.
- Model provider for semantic generation is intentionally not locked.
- Visual design is specified behaviorally, not pixel-perfectly.

# Next useful task

Give this repository to Codex and execute `CODEX_START.md`.
