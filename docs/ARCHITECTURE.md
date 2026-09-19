# Technical Architecture

## Goal

Keep the architecture small enough to build quickly while preserving a clean boundary between lexical source data, generated semantic enrichment and the browser UI.

## Runtime topology

One Rust process is sufficient initially.

```text
Browser
  │
  │ HTTP / JSON
  ▼
Axum application
  ├── static file serving
  ├── search API
  ├── word/sense API
  ├── semantic navigation API
  └── admin/import commands where appropriate
        │
        ▼
      SQLite
```

No Node.js service.
No frontend build pipeline required.
No separate graph database required.

## Rust stack

Recommended crates:

- `axum` — HTTP routing
- `tokio` — async runtime
- `serde`, `serde_json` — serialization
- `rusqlite` — SQLite access
- `tower-http` — static files, tracing/CORS if needed
- `tracing`, `tracing-subscriber` — structured logs
- `thiserror` or `anyhow` — error handling at appropriate layers
- `clap` — optional CLI for imports/generation commands
- `reqwest` — only if the generator needs HTTP model APIs

Avoid pinning architecture to any model provider.

## Suggested source tree

```text
Cargo.toml
src/
  main.rs
  app.rs
  config.rs
  error.rs

  db/
    mod.rs
    schema.rs
    queries.rs

  domain/
    mod.rs
    word.rs
    sense.rs
    category.rs
    direction.rs
    navigation.rs

  http/
    mod.rs
    search.rs
    word.rs
    health.rs

  import/
    mod.rs
    wordnet.rs

  generation/
    mod.rs
    categories.rs
    directions.rs
    ranking.rs
    validation.rs

web/
  index.html
  app.js
  styles.css

migrations/
  001_initial.sql

taskmemory/
```

This is guidance, not a mandate if a simpler coherent structure emerges.

## Application modes

The single binary exposes these mapping subcommands:

```text
wordmap serve
wordmap import-wordnet <path>
wordmap coverage
wordmap map start
wordmap map profile <run-id>
wordmap map export <run-id> <category|direction|applicability|ranking>
wordmap map worker <run-id> <stage> --command <executable> [--batch-size <items>]
wordmap map import <run-id> <stage>
wordmap map review-direction <run-id> <category> <direction> <approve|reject>
wordmap map hold <run-id> --except-partition <pilot-partition>
wordmap map validate <run-id>
wordmap map report <run-id>
wordmap map activate <run-id>
wordmap map rollback
```

All blocking database and worker operations are dispatched outside the async runtime. The worker is deliberately provider-neutral: it receives one or more positional input/output path pairs. It must write one strict output object per input and exit successfully. The importer—not the worker—is the trust boundary. Batch transport reduces repeated provider prompt overhead without merging job identity, provenance, caching or retries.

## Database access

`rusqlite` is synchronous.

Options:

1. Use one connection per blocking task and execute DB operations inside `tokio::task::spawn_blocking`.
2. Use a simple connection pool if concurrent API load requires it.

For this project, correctness and simplicity matter more than maximizing throughput.

Do not hold a `rusqlite::Connection` across async `.await` boundaries.

## Frontend architecture

Files:

```text
web/index.html
web/styles.css
web/app.js
```

Use browser APIs only:

- `fetch`
- `history.pushState`
- `popstate`
- DOM APIs
- `URLSearchParams`

The application may be implemented as a tiny SPA without a framework:

```text
/
  → renderHome()

/word/<word>?sense=<sense-id>
  → renderWordPage()

/category/<category-id>
  → renderCategory()
```

Axum should serve `index.html` as fallback for frontend routes if client-side routing is used.

Alternatively, use normal page URLs and let the JS bootstrap from `window.location`. Either is acceptable as long as browser back/forward works.

## Search flow

```text
input change
  ↓ debounce
GET /api/search?q=ang
  ↓
results
  ↓ click anger
history.pushState(..., /word/anger)
  ↓
GET /api/word/anger
  ↓
render word page
```

## Word navigation flow

```text
click "furious"
  ↓
route /word/furious?sense=...
  ↓
fetch word payload
  ↓
render same word-page layout around furious
```

Do not create a separate UI mode for directional navigation. The word page is the map.

## Category navigation flow

Clicking a category breadcrumb navigates to `/category/<category-id>` and fetches `/api/category/<category-id>`. The category lookup includes descendant memberships, deduplicates sense IDs, prioritizes broad category families before deeper descendants, uses normalized lemma and stable sense ID as deterministic tie-breakers, and returns at most 100 nodes plus the full matching count. Public category IDs use the stable slug already present in breadcrumbs.

The same SVG map surface renders a deterministic, width-aware packed category layout with compact clickable word/sense nodes. Variable spacing follows label width and collision avoidance only; it does not imply semantic distance. Clicking a member returns to `/word/<word>?sense=<sense-id>`. Shared viewport controls provide panning and centering for both map types. Request-generation guards preserve the latest route when responses arrive out of order.

## Semantic generation architecture

Source lexical data and generated semantic data must be separable.

```text
WordNet tables
   stable IDs
      │
      ├── generated category assignments
      ├── generated direction definitions
      ├── generated rankings
      └── generated validations
```

A generation run should have an ID.

If generated data is poor, we should be able to delete the run's enrichment and regenerate without re-importing WordNet.

Generated data is now published through an active-run pointer. A staged run remains invisible until structural validation succeeds and `map activate` is called. The previous active run ID is retained for `map rollback`.

`map hold` supports a small first preview without pretending the rest of the corpus was enriched: unprocessed candidates outside one completed pilot become explicit `needs_review` outcomes. A run becomes immutable after publication; broader coverage belongs in a new generation run.

## Performance

The lexical dataset is small enough for SQLite.

Indexes should cover:

- normalized lemma search
- sense by lemma
- category parent/child lookup
- direction by category
- ranking members by direction
- neighbor lookup

Do not add distributed infrastructure.
