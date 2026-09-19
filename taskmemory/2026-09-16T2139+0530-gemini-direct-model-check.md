# Task

Stop the GLM pilot, try Gemini 3.8 Flash without batch for one WordMap job, and expose its exact input/output.

# What changed

- Stopped the active GLM comparison process; no further GLM calls were made.
- Added a one-job Gemini runner that saves the request, response, and parsed output without importing them into SQLite.
- First submitted the selected job through OpenRouter's discounted asynchronous batch route, then stopped local polling when the user requested a direct call.
- Added a direct-call option to the same runner and documented the model-check commands and GLM stop decision.

# Decisions

- Used run 5's `applicability:becoming-angry-oewn:intensity:0000` job so the input contains four clear verb senses and can be compared directly with a stored output.
- Direct Gemini request used `google/gemini-3.8-flash`, strict JSON-schema response format, and the existing WordMap applicability guidance.
- The direct answer is an evaluation artifact only. No mapping run or active site data changed.
- The separately submitted batch may continue server-side; stopping its local poller does not cancel it.

# Files changed

- `scripts/try-gemini-batch.py`
- `docs/MAPPING_RUNBOOK.md`
- `taskmemory/2026-09-16T2139+0530-gemini-direct-model-check.md`
- Ignored local artifacts under `.wordmap-work/model-eval/gemini-3.8-flash-batch-becoming-angry/`

# Validation performed

- Direct API answer passed JSON schema, job envelope, and exact synset accounting.
- Included-synset set matched the stored run-5 answer exactly (Jaccard 1.0); exclusion reasons were similar.
- Direct API reported 778 input tokens, 894 output tokens (678 reasoning), and $0.003936 cost.
- Three offline Python tests and `git diff --check` passed.

# Known issues

- One matching example does not establish model quality across category, direction, and ranking stages.
- The earlier batch was last observed `in_progress` with 0 completed / 0 failed; it could finish and bill separately.
- GLM comparison artifacts include partial responses and a third non-JSON completion whose usage was not captured by the old comparison runner.

# Next useful task

Review the exact direct request and output files with the user. If the result is acceptable, design a small multi-stage Gemini pilot with strict accounting and a separate generation-run identity before bulk work.
