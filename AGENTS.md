# AGENTS.md — WordMap

This repository is being built incrementally with a human directing Codex task by task.

Do not assume future requirements beyond these documents. Do not redesign the product into a generic dictionary, thesaurus, chatbot, semantic-search interface, or embedding visualization.

## Product invariant

WordMap is a map of words/senses navigated through named semantic directions.

The invariant is:

```text
word → sense → category → inherited directions → relative position → directional neighbors
```

The user starts with a word. The system does not require a natural-language query.

## Technology invariants

Use:

- Rust
- Axum
- Tokio
- SQLite
- rusqlite
- Serde
- plain HTML
- plain CSS
- vanilla JavaScript

Do not add a frontend framework.

Do not add Node.js as a runtime or build requirement.

The frontend must be runnable as static files served by the Rust application.

## UI invariants

1. The home page starts with a prominent search box.
2. After selecting a word, navigation happens on a word page.
3. On the word page, the search box moves to / remains at the top.
4. The word page is a graph-first Semantic Compass centered on the selected sense.
5. Named semantic directions radiate from the focal sense; ordered neighbors appear along those directions.
6. Every visible neighboring word is clickable and recenters the graph on its sense.
7. Semantic-delta information should explain what changes along an edge/direction when available.
8. Do not make chat the primary UI.
9. A flat "related words" list or force-directed embedding cloud is not an acceptable substitute for the Semantic Compass.

## Semantic invariants

- Categorize senses, not raw spellings.
- One spelling may resolve to multiple senses.
- Categories form a hierarchy.
- Categories may define directions.
- Child categories inherit applicable directions from ancestors.
- Directions may be scalar/ordered or typed/categorical.
- Prefer relative ordering over invented decimal precision.
- A generated semantic assertion must retain provenance and confidence.
- Generated data must be replaceable without changing application code.

## Data-source invariant

Use WordNet-compatible lexical data as the baseline lexical skeleton. Preserve source identifiers so source data can be re-imported without losing generated enrichment.

## Implementation style

- Keep modules small and explicit.
- Avoid speculative abstractions.
- Prefer boring Rust over clever Rust.
- Use typed domain structs.
- Separate source lexical data from generated semantic enrichment.
- Keep DB migrations/schema under version control.
- Return structured errors from APIs.
- Add tests for parsing, sense lookup, direction inheritance, neighbor ordering and API responses.
- Log import and generation failures; do not silently skip them.

## Task memory

At the end of each meaningful task, create a timestamped Markdown file in `taskmemory/`.

Filename format:

```text
YYYY-MM-DDTHHMM+ZZZZ-short-task-name.md
```

Each file should include:

```text
# Task

# What changed

# Decisions

# Files changed

# Validation performed

# Known issues

# Next useful task
```

Do not create `backlog.md` unless explicitly requested.

## Working behavior

When starting a task:

1. Read `docs/README.md`.
2. Read `docs/PRODUCT_SPEC.md`.
3. Read the relevant design/spec files.
4. Read the latest `taskmemory/` entry.
5. Make the smallest coherent implementation that satisfies the current task.
6. Run tests/build.
7. Update task memory.

Do not silently change product semantics to simplify implementation.
