# Task

Prepare to continue WordMap semantic jobs in small Gemini 3.8 Flash batches.

# What changed

- Added a resumable OpenRouter Batch API transport for the four existing semantic stages.
- Added request persistence, batch-ID polling, strict per-job schema/envelope/reference validation, and output-file collection without direct SQLite writes.
- Added an explicit run-model guard, offline tests, and operator instructions.

# Decisions

- The existing run 5 is `codex-runtime-selected`; the transport refuses Gemini submission to that run until a provenance strategy is chosen. The user was asked whether to use a separate Gemini-pinned run or mixed-model run 5 with per-job provenance.
- No new production batch was submitted or imported while that choice was pending.
- OpenRouter batch requests group independent same-stage jobs; the provider's batch is asynchronous and may take up to 24 hours.

# Files changed

- `scripts/openrouter-semantic-batches.py`
- `tests/test_openrouter_semantic_batches.py`
- `docs/MAPPING_RUNBOOK.md`
- `taskmemory/2026-09-16T2155+0530-prepare-gemini-semantic-batches.md`

# Validation performed

- Python offline test suite: 6 passed.
- Rust test suite: 23 passed.
- The transport CLI help and non-billable run-5 guard were checked.

# Known issues

- The batch transport has not yet been exercised end-to-end on a new production run.
- A crash between remote batch acceptance and local ID persistence can create a duplicate-submission risk; check the provider batch list in that case.
- Model provenance choice blocks production Gemini submission to run 5.

# Next useful task

After the user chooses provenance: create or adapt a correctly labeled run, submit one four-job category batch, poll and validate it, import only accepted outputs, then continue stage-by-stage through the chosen partition.
