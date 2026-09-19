# Task

Continue the WordMap corpus mapping with Gemini 3.8 Flash in batches, while reusing run 5's 502 successful jobs.

# What changed

- Added migration 003 for per-job model/provider/batch provenance and backfilled 528 terminal run-5 jobs.
- Added a run-fork script and created run 6 as a provenance-aware copy of run 5's staged state.
- Run 6 inherited 4,604 candidates, 107,519 source-synset accounting rows, 502 successful jobs, 26 review outcomes, 137 generated categories, 62 directions, and 97 rankings.
- Added a resumable Gemini Batch API transport with saved requests and provider IDs, independent same-stage items, strict validation, retry-safe selection and per-job provenance recording.
- Added an importer guard so a mixed-model run cannot import a job without model provenance.
- Exported 27 `verb.body` category jobs and submitted them in seven 3–4-item Gemini batches.

# Decisions

- Kept run 5's semantic state intact for audit. Run 6's manifest explicitly says it combines inherited Codex-runtime work with new Gemini 3.8 Flash work; individual jobs identify their actual model.
- Did not regenerate or re-bill the 502 completed jobs.
- Used discounted asynchronous OpenRouter batches and did not import responses while the provider still reports `in_progress`.

# Files changed

- `migrations/003_mapping_job_provenance.sql`
- `src/db/mod.rs`
- `src/db/mapping.rs`
- `scripts/fork-mapping-run.py`
- `scripts/openrouter-semantic-batches.py`
- `tests/test_openrouter_semantic_batches.py`
- `docs/MAPPING_RUNBOOK.md`
- `docs/WORDNET_MAPPING_PLAN.md`
- `taskmemory/2026-09-16T2205+0530-fork-run6-and-submit-gemini-batches.md`
- Ignored local state under `.wordmap-work/6/` and `.wordmap-work/openrouter-batches/6/`.

# Validation performed

- `cargo test --quiet`: 23 passed.
- Python offline tests: 6 passed.
- Run-6 report matches run 5's finished counts before new imports; provenance contains 528 inherited Codex-runtime records.
- The first seven batch submissions were accepted by OpenRouter and are saved by ID; the latest poll found all seven `in_progress`.

# Known issues

- OpenRouter batches are asynchronous and may take up to 24 hours. The 27 submitted jobs remain exported, not imported, until validated completions arrive.
- Novel direction review still uses the existing independent Codex reviewer; review decisions are not yet recorded in the new per-job provenance table because they are not mapping jobs.
- A crash between remote batch acceptance and saving its ID may require manual provider-batch-list inspection before retry to avoid duplicate billing.

# Next useful task

Poll and collect run-6 category batches, inspect semantic quality and contract errors, import valid `verb.body` category outputs, retry only invalid items, then proceed with direction/review/applicability/ranking stages in the same partition.
