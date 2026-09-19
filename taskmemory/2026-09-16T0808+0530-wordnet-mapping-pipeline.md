# Task

Implement the complete staged process for mapping the remaining Open English WordNet corpus into WordMap categories, semantic directions and ordered neighbors, while making the work resumable by GPT-5.5-sized bounded tasks.

# What changed

- Added migration 002 with source sense relations, mapping run/job state, complete synset accounting, run-scoped category/direction/ranking overlays, novel-direction review proposals and an atomic active-run registry.
- Extended the OEWN importer to retain nested `SenseRelation` assertions idempotently and report resolved/unresolved counts.
- Added deterministic noun/verb hierarchy profiling and adjective/adverb relation-component profiling. Every source synset receives a candidate or terminal outcome.
- Added strict, hash-bound JSON export/import contracts for category, direction, applicability and ranking stages. Malformed or stale jobs are quarantined independently.
- Added a provider-neutral hybrid worker that executes one configured command per input/output file pair.
- Added explicit approval/rejection for novel direction slugs before they can produce downstream work or appear in application reads.
- Added bounded applicability/ranking batches, stable ranking anchors, tie/ordinal constraint merging, cycle rejection and sense-level ranking expansion.
- Added deterministic validation, reports, activation and rollback. Normal reads now include only fixture/source data plus the active generated run.
- Extended coverage reporting with source relation and mapping-run state.
- Added a version-controlled curation area and an exact mapping runbook.
- Imported 119,923 unique OEWN sense relations into the local database.
- Started/profiled local mapping run 2 and exported 30 `noun.feeling` category pilot jobs.

# Decisions

- SQLite is the authoritative job ledger; `.wordmap-work/` JSON files are disposable model handoff artifacts.
- WordMap does not embed a model provider or credentials. A worker executable receives input and output paths, while Rust remains the validation/import trust boundary.
- Novel direction names are quarantined until human review; registered directions can be reused automatically.
- Activation is a pointer update after validation, never an in-place rewrite of source or prior generated data.
- A corpus run is complete when every unit has an explicit outcome, including legitimate `not_comparable`, `insufficient_members` and `needs_review` results.

# Files changed

- `Cargo.toml`, `Cargo.lock`
- `migrations/002_mapping_pipeline.sql`
- `src/db/mapping.rs`
- `src/db/mod.rs`, `src/db/category.rs`
- `src/importer/mod.rs`
- `src/main.rs`, `src/error.rs`
- `docs/README.md`
- `docs/WORDNET_MAPPING_PLAN.md`
- `docs/MAPPING_RUNBOOK.md`
- `docs/DATA_PIPELINE.md`
- `docs/DATA_MODEL.md`
- `docs/ARCHITECTURE.md`
- `docs/ACCEPTANCE_TESTS.md`
- `data/curation/README.md`

# Validation performed

- `cargo fmt --check`
- `cargo test` — 17 passed
- `cargo build`
- `cargo clippy --all-targets -- -D warnings`
- `node --check web/app.js`
- `git diff --check`
- Full OEWN re-import — 119,923 unique sense relations, zero unresolved synset or sense relations
- Full deterministic profile — 107,519/107,519 source synsets accounted for; 4,604 candidate scopes; 80,554 candidate synsets; 26,965 insufficient synsets
- `cargo run -- coverage`
- `cargo run -- map report 2`

# Known issues

- Run 2 is deliberately not validated or active. Its 30 exported `noun.feeling` category jobs still require semantic output, followed by direction, applicability and ranking stages.
- No external model worker command/API credentials were provided, so this task did not spend on or call a model API.
- Generated delta prose remains a later enrichment; valid ranked navigation does not depend on it.
- `src/db/mapping.rs` is functionally separated but large and is a candidate for a mechanical module split after the pilot contract stabilizes.

# Next useful task

Configure a model worker or manually complete the 30 files in `.wordmap-work/2/category/input`, import them, inspect/quarantine results, then process the `noun.feeling` pilot through direction review, applicability and ranking before expanding to the other rollout pilots.
