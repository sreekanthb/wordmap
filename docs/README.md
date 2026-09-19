# VocabNav — Codex Handoff

VocabNav is a navigable semantic map of English vocabulary.

A user starts from a word, not from a natural-language query. VocabNav resolves the word into one or more senses, places the selected sense inside a semantic category hierarchy, exposes the semantic directions that apply to that category, and lets the user move through nearby words by following those directions.

The product is intentionally different from a dictionary, thesaurus, reverse dictionary, or generic embedding search.

## Core idea

```text
WORD
  ↓
SENSE
  ↓
CATEGORY
  ↓ inherits
SEMANTIC DIRECTIONS
  ↓
RELATIVE POSITION / ORDER
  ↓
DIRECTIONAL NEIGHBORS
```

Examples:

```text
anger
  + intensity → fury → rage
  - intensity → irritation → annoyance
  + duration → resentment
  + injustice-orientation → indignation → outrage
```

```text
chair
  + comfort → armchair → recliner
  + capacity → bench
  - height → stool
  + work-orientation → office chair
```

## Required implementation stack

- Backend: Rust
- HTTP server: Axum
- Async runtime: Tokio
- Database: SQLite
- SQLite access: rusqlite; run blocking DB work with `tokio::task::spawn_blocking` when needed
- Serialization: Serde / serde_json
- Static files: plain HTML, CSS and JavaScript
- Frontend: vanilla JavaScript only
- No React, Vue, Svelte, Angular, HTMX, Alpine, jQuery or frontend framework
- No CSS framework required
- Lexical source: Open English WordNet / WordNet-compatible data

Do not introduce additional infrastructure unless the current task actually requires it.

## Local preview

Run from the repository root:

```sh
cargo run -- serve
```

Open [VocabNav](http://127.0.0.1:3000). The existing sample vocabulary is ready for UI review:

- [anger](http://127.0.0.1:3000/word/anger): intensity, persistence, and injustice orientation.
- [chair](http://127.0.0.1:3000/word/chair): comfort, capacity, and portability.
- [perhaps](http://127.0.0.1:3000/word/perhaps): certainty.
- [bank](http://127.0.0.1:3000/word/bank): switch between financial institution and river edge.

Hover or focus a neighboring word to inspect its direction and complete sense meaning; click or press Enter/Space to recenter. On touch screens, tap once to inspect and again to explore. Drag or scroll the map when it extends beyond the viewport, and use **Center map** to return to the focal sense. Browser Back/Forward restores earlier words and senses.

Semantic explanations appear when supplied by the API. Current sample data provides direction labels without authored delta explanations. The Open English WordNet 2025 lexical source is imported for broad search, sense, and category coverage. The first generated `noun.feeling` pilot is active with 29 enriched categories and 43 rankings; remaining corpus partitions are held out for later reviewed runs.

The completed portions of staged run 3 can be inspected without replacing the
active map: open [eat in run 3](http://127.0.0.1:3000/word/eat?run=3) or append
`run=3` to another word URL. Preview navigation keeps the selected run and
starts at a mapped sense when one exists. Ordinary URLs still show run 2.

## Primary UX

### Home

The application opens to a minimal search-first page.

```text
             VOCABNAV

      [ Search for a word... ]
```

Nothing should compete with the search box.

### Word page / Semantic Compass

After a successful search, the search box becomes the persistent top control. The selected sense's Semantic Compass occupies the left side of the word page, with a visible selectable meanings panel on the right; on narrow screens the meanings panel stacks below it.

```text
[ Search VocabNav...                                      ]

Feeling › Emotion › Negative emotion › Anger

                           MORE INTENSE
                                ↑
                              rage
                                │
                             furious
                                │
                               ANGER
                         ↙                ↘
                 resentment          indignation
             more persistent       more injustice-based
```

Named semantic directions are explicit. Ordered neighboring senses are placed along those directions. Hover/focus can explain the semantic delta; clicking a neighbor recenters the graph on that word/sense. The word page is the exploration surface. See `UI_SPEC.md` for the complete graph interaction model.

Category breadcrumbs are clickable: clicking [emotion](http://127.0.0.1:3000/category/emotion), for example, opens compact word-sized tiles from that category and its descendants. Hover or focus a tile to see its full meaning; on touch, tap once to reveal it and again to open its sense map. The category presents up to 100 tiles per page, with `<` and `>` buttons beside the range count for navigation. Broad category families remain first in deterministic order. See `UI_SPEC.md` section 8.

## Handoff files

- `../AGENTS.md` — rules Codex must follow
- `PRODUCT_SPEC.md` — product definition and non-goals
- `SEMANTIC_MODEL.md` — semantic representation
- `ARCHITECTURE.md` — Rust + vanilla JS technical architecture
- `DATA_MODEL.md` — database entities and schema guidance
- `DATA_PIPELINE.md` — WordNet ingestion and generated semantic enrichment
- `WORDNET_MAPPING_PLAN.md` — resumable full-corpus execution plan and runtime-selected Codex task sequence
- `MAPPING_RUNBOOK.md` — exact CLI sequence and JSON handoff/worker contract
- `API_SPEC.md` — backend API
- `UI_SPEC.md` — home/search/word-page behavior
- `ACCEPTANCE_TESTS.md` — functional acceptance criteria
- `CODEX_START.md` — first implementation task
- `LICENSE_NOTES.md` — lexical-source licensing reminder
- `../taskmemory/` — timestamped implementation memory

## Development principle

Favor a complete, inspectable semantic map over perfect lexicographic correctness. Generated semantic data may be wrong and can be regenerated. The data model, navigation semantics, source provenance, and ability to inspect errors must remain sound.
