# Task

Switch future WordNet semantic generation from GPT-5.5 to GPT-5.6 Sol without mixing model provenance inside an existing generation run.

# What changed

- Changed the `map start` default model to `gpt-5.6-sol` and the default prompt version to `wordmap-batched-v2`.
- Changed the stateless semantic worker fallback model to `gpt-5.6-sol`.
- Made the semantic worker resolve its model from the immutable run manifest and reject a conflicting `WORDMAP_CODEX_MODEL` override.
- Made independent direction review resolve its model from `generation_runs` and reject a conflicting override.
- Updated the current mapping documentation to designate GPT-5.6 Sol as the sole model for future corpus generation.
- Preserved GPT-5.5 run 3 as an inactive audit artifact.
- Created and profiled run 4 with `gpt-5.6-sol` and `wordmap-batched-v2`; no semantic model jobs were executed.

# Decisions

- Do not relabel or continue run 3 with Sol because it already contains GPT-5.5 results.
- Use run 4 for all subsequent semantic jobs so run-level provenance remains truthful.
- Treat a model override that differs from the recorded run model as an error instead of silently producing mixed-model output.

# Files changed

- `src/main.rs`
- `scripts/codex-semantic-worker.py`
- `scripts/review-direction-proposals.py`
- `docs/README.md`
- `docs/DATA_PIPELINE.md`
- `docs/WORDNET_MAPPING_PLAN.md`
- `docs/MAPPING_RUNBOOK.md`
- `taskmemory/2026-09-16T1342+0530-switch-mapping-to-sol.md`
- Local ignored state in `wordmap.sqlite3` and `.wordmap-work/4/`

# Validation performed

- `cargo test` passed all 22 tests.
- Python syntax compilation passed with its bytecode cache redirected to `/tmp`.
- The worker resolved run 3 as `gpt-5.5` and rejected a `gpt-5.6-sol` override.
- The worker resolved run 4 as `gpt-5.6-sol` from its manifest.
- Run 4 profiling accounted for all 107,519 source synsets as 80,554 candidate synsets and 26,965 insufficient-member synsets across 4,604 candidate scopes.
- `git diff --check` passed before the final documentation update.

# Known issues

- Run 4 has not executed any semantic model jobs yet.
- The fused one-call semantic-map contract remains documented but not implemented; the current worker batches the existing four stages.
- Run 2 remains the active GPT-5.5 pilot until a complete Sol run is validated and activated.

# Next useful task

Run one controlled GPT-5.6 Sol partition in run 4, inspect its category and direction quality, then continue the remaining partitions using the optimized batched worker.
