# Task

Switch new WordMap semantic jobs from asynchronous OpenRouter batches to normal direct Gemini 3.8 Flash calls, then run a semantic job.

# What changed

- Added `scripts/openrouter-direct-semantic-jobs.py`, which sends one normal chat-completions request per job and saves request/response/output for local retry without repeat billing.
- The direct script validates schema, envelope and source references, writes per-job Gemini/OpenRouter provenance, and avoids jobs already in the seven prior in-flight batches.
- Disabled new batch submissions in `scripts/openrouter-semantic-batches.py`; it remains available only to collect the earlier batches.
- Exported `noun.phenomenon` category inputs, ran one direct Gemini job, and imported its validated `not_comparable` result into run 6.
- Updated the mapping runbook and execution plan to use direct calls going forward.

# Decisions

- Did not duplicate any of the 27 `verb.body` jobs already submitted through the batch API. Their requests remain in progress and should be collected when complete.
- Chose `category:scope:noun.phenomenon:oewn-11429173-n:03004` as a fresh direct job. Its heterogeneous chemistry scope was marked `not_comparable`; inspection of the supplied definitions supports that decision.

# Files changed

- `scripts/openrouter-direct-semantic-jobs.py`
- `scripts/openrouter-semantic-batches.py`
- `docs/MAPPING_RUNBOOK.md`
- `docs/WORDNET_MAPPING_PLAN.md`
- `taskmemory/2026-09-16T2211+0530-switch-gemini-to-direct-jobs.md`
- Ignored local request/response/output state under `.wordmap-work/openrouter-direct/6/`.

# Validation performed

- Direct API response passed the checked-in schema, exact job envelope and supplied-ID checks; Rust import reported 1 imported, 0 quarantined.
- The run-6 report increased successful jobs from 502 to 503, with 1 additional `not_comparable` candidate and zero validation errors.
- Per-job provenance records `google/gemini-3.8-flash` and `openrouter-direct` for the imported job.
- OpenRouter reported 1,743 prompt tokens, 1,243 completion tokens, and $0.0059685 cost.
- Six Python tests and 23 Rust tests passed; `git diff --check` passed.

# Known issues

- Seven previously submitted `verb.body` batches remain in progress; no direct duplicate of those jobs should be sent.
- The rest of `noun.phenomenon` remains exported and unprocessed.

# Next useful task

Continue `noun.phenomenon` through direct category calls and imports, inspect quality, then run direction/review/applicability/ranking for categories that were kept. Separately collect the seven earlier `verb.body` batches when they complete.
