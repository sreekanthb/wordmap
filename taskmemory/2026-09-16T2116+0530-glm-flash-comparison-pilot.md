# Task

Prepare a GLM 5.3 Flash-only pilot against existing WordMap semantic-mapping outputs.

# What changed

- Added a read-only Python standard-library runner that samples paired run-5 mapping inputs and stored outputs across category, direction, applicability and ranking stages.
- Added strict local output-contract, envelope and supplied-ID checks; per-stage agreement and token-usage reports; resumable per-job artifacts.
- Documented dry-run and explicit billable-run commands in the mapping runbook.
- Added offline tests for existing-output validation, schema errors and ranking-order comparison.

# Decisions

- The pilot defaults to `z-ai/glm-5.3-flash` only. No GPT-4.1 mini calls are made.
- `--execute` and `OPENROUTER_API_KEY` are both required for API calls. No calls were made while preparing the runner.
- Test answers are never imported into SQLite or run 5. The stored answers are references, not semantic ground truth.
- Sample selection is deterministic and rotates across available parts of speech.

# Files changed

- `scripts/compare-semantic-models.py`
- `tests/test_compare_semantic_models.py`
- `docs/MAPPING_RUNBOOK.md`
- `taskmemory/2026-09-16T2116+0530-glm-flash-comparison-pilot.md`

# Validation performed

- Three offline comparison-runner tests passed.
- Twelve-job dry run selected three jobs from each stage without network access.
- `cargo test`: 23 passed.
- `git diff --check` passed.

# Known issues

- No live API result exists yet; actual GLM output quality and routed cost remain unmeasured.
- Automated contract checks cannot decide which semantically different answer is correct; human review is needed before changing the mapping model.

# Next useful task

Set `OPENROUTER_API_KEY` in the environment, run a bounded 40-job pilot with `--per-stage 10 --execute`, inspect disagreements and reported cost, then decide whether to adopt GLM for future runs.
