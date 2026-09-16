# Codex Start Task

Implement WordMap incrementally from this repository handoff.

Read, in order:

1. `../AGENTS.md`
2. `PRODUCT_SPEC.md`
3. `SEMANTIC_MODEL.md`
4. `ARCHITECTURE.md`
5. `DATA_MODEL.md`
6. `API_SPEC.md`
7. `UI_SPEC.md`
8. `ACCEPTANCE_TESTS.md`
9. latest file in `taskmemory/`

## First task

Build the smallest end-to-end Rust + vanilla-JS application that proves the WordMap interaction model using deterministic fixture data before running corpus-wide semantic generation.

### Backend

Create a Rust application using:

- Axum
- Tokio
- Serde
- SQLite / rusqlite

Provide:

```text
GET /api/health
GET /api/search?q=
GET /api/word/:word
GET /api/sense/:sense_id
```

Create the initial SQLite schema/migration.

### Fixture semantic data

Add enough deterministic data to demonstrate:

#### anger

```text
category:
state > mental state > emotion > anger family

intensity:
annoyance < irritation < anger < fury < rage

persistence:
anger < resentment < bitterness

injustice orientation:
anger < indignation < outrage
```

#### chair

```text
category:
entity > physical object > artifact > furniture > seating furniture

comfort:
stool < chair < armchair < recliner

capacity:
chair < loveseat < bench
```

#### bank

At least two distinct senses:

- financial institution
- river edge

They must have different category paths.

#### perhaps

Provide at least one semantic direction involving epistemic certainty/probability so the architecture proves it can handle non-object/function vocabulary.

These fixtures are not authoritative lexicography. They exist to prove the mechanics.

### Frontend

Use only:

```text
web/index.html
web/styles.css
web/app.js
```

Implement:

#### Home

- centered/prominent search box
- autocomplete from `/api/search`

#### Word page

After selecting a word:

- search box appears at the top
- word + gloss
- sense selector when needed
- category breadcrumb
- graph-first Semantic Compass implemented with vanilla-JS SVG
- focal sense at the center
- 4–8 named semantic directions/axes when data is available
- ordered neighbor nodes placed along each direction
- semantic-delta hover/focus behavior when delta data exists
- clickable directional neighbors

Clicking a neighbor recenters/redraws the same semantic graph around that word/sense. Do not implement direction cards as the primary navigation UI and do not use a force-directed layout.

Implement browser history/back/forward.

### Validation

Before ending the task:

- run `cargo fmt --check` or format then verify
- run `cargo test`
- run `cargo build`
- manually or programmatically verify the API fixtures
- verify `/`, `/word/anger`, `/word/bank` direct routes
- verify no frontend framework or Node dependency was introduced

### End-of-task memory

Create a timestamped `taskmemory/*.md` entry documenting:

- what was implemented
- architecture decisions
- files changed
- commands/tests run
- known limitations
- next useful task

## Do not do yet

Do not spend this first task generating semantic data for the entire WordNet corpus.

The next task after the interaction model works should be WordNet ingestion into the same schema, followed by category/direction generation.
