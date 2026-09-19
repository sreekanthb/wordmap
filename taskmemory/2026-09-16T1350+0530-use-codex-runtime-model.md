# Task

Make WordNet semantic workers use the Codex runtime model selected for their execution environment instead of passing a project-pinned model ID.

# What changed

- Removed `--model` and `--ignore-user-config` from both the semantic worker and independent direction-review Codex invocations.
- Changed `map start` to reject `--model` and record `codex-runtime-selected` as the generation policy.
- Scoped the semantic-output cache by Codex runtime session identity when the exact model ID is intentionally not pinned.
- Updated mapping documentation to describe runtime-selected operation.
- Created and profiled run 5 with the `codex-runtime-selected` policy and `wordmap-batched-v2` prompt version.

# Decisions

- The current conversation model is not exposed to child process environment variables, so the worker cannot truthfully copy its model ID.
- Omitting `--model` lets Codex select the configured runtime model for the executing environment.
- WordMap records the selection policy, not an asserted model ID, because the CLI does not expose the resolved model in the strict final-message output used by this pipeline.
- Run 5, rather than runs 3 or 4, is the only run permitted for future corpus work under this policy.

# Files changed

- `src/main.rs`
- `scripts/codex-semantic-worker.py`
- `scripts/review-direction-proposals.py`
- `docs/README.md`
- `docs/DATA_PIPELINE.md`
- `docs/WORDNET_MAPPING_PLAN.md`
- `docs/MAPPING_RUNBOOK.md`
- `taskmemory/2026-09-16T1350+0530-use-codex-runtime-model.md`
- Local ignored state in `wordmap.sqlite3` and `.wordmap-work/5/`

# Validation performed

- `codex exec --help` confirms `--model` is optional and `--ignore-user-config` prevents loading Codex user configuration.
- Run 5 profiling accounted for all 107,519 source synsets as 80,554 candidate synsets and 26,965 insufficient-member synsets across 4,604 candidate scopes.
- No semantic model worker was invoked while creating or profiling run 5.

# Known issues

- The resolved model ID is not present in this environment's child-process variables or current strict worker output, so the run can record only the runtime-selected policy.
- Run 5 has not executed semantic model jobs yet.
- The fused one-call semantic-map contract remains documented but is not yet implemented.

# Next useful task

Use run 5 for one controlled runtime-selected partition, inspect its semantic quality, then continue optimized batched processing if accepted.
