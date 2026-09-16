# Task

Create an efficient, complete WordNet semantic-mapping plan that can be executed safely in bounded tasks by GPT-5.5.

# What changed

- Added an execution-ready WordNet mapping plan covering source ingestion, deterministic profiling, POS-specific candidate construction, normalized category decisions, direction selection, participant selection, ranking, validation, activation, rollback, and full-corpus rollout.
- Defined the distinction between broad direction scopes and smaller ranking scopes.
- Defined strict category, direction, and ranking JSON contracts so a model never reads or writes SQLite directly.
- Added deterministic batching, hashing, caching, retry, terminal-accounting, provenance, and quality-gate requirements.
- Added twelve ordered implementation tasks with explicit stop boundaries suitable for GPT-5.5.
- Identified the currently unimported OEWN sense-level relations as a hard prerequisite, especially for adjective and adverb mapping.
- Added the generated model-handoff workspace to `.gitignore`.
- Linked the new plan from the documentation index and stable data-pipeline specification.

# Decisions

- Synsets, not individual spellings, are the primary unit for generation; accepted synset ranks expand to their member senses.
- Rust performs candidate construction, validation, merging, publication, and coverage accounting. The model performs only bounded semantic decisions over allowed IDs.
- Full processing means every source unit has an explicit outcome. It does not mean inventing scalar directions for proper names, singletons, or categories with no meaningful comparison.
- Generated assertions must be staged by run and become visible only through atomic activation. The current schema must be hardened before corpus generation begins.
- Noun and verb groups use hypernym structure; adjectives and adverbs additionally require sense-level similar, antonym, derivation, pertainym, attribute, and participle evidence.
- Broad categories own reusable directions, while smaller coherent ranking scopes prevent meaningless global ordering.

# Files changed

- `.gitignore`
- `docs/README.md`
- `docs/DATA_PIPELINE.md`
- `docs/WORDNET_MAPPING_PLAN.md`
- `taskmemory/2026-09-16T0609+0530-plan-wordnet-mapping.md`

# Validation performed

- Read the product, semantic model, architecture, data model, data pipeline, current schema, importer, coverage implementation, and latest task memory.
- Queried the live database to confirm 127,311 words, 185,154 senses, 107,519 OEWN synsets/categories, 234,810 source relations, and only 25 senses with generated directions/neighbors.
- Inspected the OEWN source and confirmed that sense-level relations are present but not imported, including approximately 73,540 derivations, 7,988 antonyms, and 7,372 pertainyms.
- Checked that the plan preserves the existing WordMap product and technology invariants.
- No Rust code changed, so build and runtime tests were not required for this documentation-only task.

# Known issues

- This task defines the process but does not implement the versioned generation schema, job runner, sense-relation import, profiler, or semantic enrichment.
- The working directory is not currently recognized as a Git worktree, so Git diff validation was unavailable.

# Next useful task

Implement Task 1 from `docs/WORDNET_MAPPING_PLAN.md`: versioned generation-run activation and job-state storage, including tests proving staged runs cannot affect normal browsing and that rollback restores the previous active run.
