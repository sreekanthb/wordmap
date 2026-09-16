# WordMap — Codex Handoff

WordMap is a navigable semantic map of English vocabulary.

A user starts from a word, not from a natural-language query. WordMap resolves the word into one or more senses, places the selected sense inside a semantic category hierarchy, exposes the semantic directions that apply to that category, and lets the user move through nearby words by following those directions.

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

Open [WordMap](http://127.0.0.1:3000). The existing sample vocabulary is ready for UI review:

- [anger](http://127.0.0.1:3000/word/anger): intensity, persistence, and injustice orientation.
- [chair](http://127.0.0.1:3000/word/chair): comfort, capacity, and portability.
- [perhaps](http://127.0.0.1:3000/word/perhaps): certainty.
- [bank](http://127.0.0.1:3000/word/bank): switch between financial institution and river edge.

Hover or focus a neighboring word to inspect its direction and complete sense meaning; click or press Enter/Space to recenter. On touch screens, tap once to inspect and again to explore. Drag or scroll the map when it extends beyond the viewport, and use **Center map** to return to the focal sense. Browser Back/Forward restores earlier words and senses.

Semantic explanations appear when supplied by the API. Current sample data provides direction labels without authored delta explanations. The Open English WordNet 2025 lexical source is imported for broad search, sense, and category coverage; generated semantic-direction enrichment remains limited to the sample maps.

## Primary UX

### Home

The application opens to a minimal search-first page.

```text
             WORDMAP

      [ Search for a word... ]
```

Nothing should compete with the search box.

### Word page / Semantic Compass

After a successful search, the search box becomes the persistent top control and the main viewport becomes a graph centered on the selected sense.

```text
[ Search WordMap...                                      ]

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

Category breadcrumbs are clickable: clicking [emotion](http://127.0.0.1:3000/category/emotion), for example, opens a map containing up to 100 sense-specific word nodes from that category and its subcategories. The emotion map spans broad families such as anger, fear, joy, love, sadness, happiness, surprise, shame, disgust and desire. Clicking a word returns to its specific sense map. Broad category families are placed first, with normalized-word ordering inside each hierarchy depth; hover or keyboard focus reveals the matching gloss. Large maps support dragging, scrolling, and keyboard navigation, with **Center map** returning to the category. Counts indicate when the 100-node limit truncates results. See `UI_SPEC.md` section 8.

## Handoff files

- `../AGENTS.md` — rules Codex must follow
- `PRODUCT_SPEC.md` — product definition and non-goals
- `SEMANTIC_MODEL.md` — semantic representation
- `ARCHITECTURE.md` — Rust + vanilla JS technical architecture
- `DATA_MODEL.md` — database entities and schema guidance
- `DATA_PIPELINE.md` — WordNet ingestion and generated semantic enrichment
- `WORDNET_MAPPING_PLAN.md` — resumable full-corpus execution plan and bounded GPT-5.5 task sequence
- `API_SPEC.md` — backend API
- `UI_SPEC.md` — home/search/word-page behavior
- `ACCEPTANCE_TESTS.md` — functional acceptance criteria
- `CODEX_START.md` — first implementation task
- `LICENSE_NOTES.md` — lexical-source licensing reminder
- `../taskmemory/` — timestamped implementation memory

## Development principle

Favor a complete, inspectable semantic map over perfect lexicographic correctness. Generated semantic data may be wrong and can be regenerated. The data model, navigation semantics, source provenance, and ability to inspect errors must remain sound.
