# Task

Document and begin the remaining-corpus token/speed optimization, finish the interrupted `noun.relation` partition, and run exactly one unimported GPT-5.6 Luna category classification for human verification.

# What changed

- Added the remaining-corpus optimized execution strategy to the mapping plan, runbook, data pipeline, and architecture documentation.
- Added `map worker --batch-size`, preserving one job row, input hash, output file, import decision, and retry state per item while sending multiple input/output pairs to one worker process.
- Upgraded the stateless Codex semantic worker to process strict same-stage batches of up to eight items.
- Added a content-addressed semantic-output cache keyed by normalized payload, stage, schema, prompt version, and model.
- Limited new category direction decisions to the best zero, one, or two directions.
- Bounded direction generation to the nine core directions plus the most relevant registered directions, capped at 24 entries.
- Kept independent proposal review against the complete registry and added batched review transport for subsequent partitions.
- Made direction-output regeneration reconcile stale pending proposals and category bindings.
- Completed `noun.relation`: 12 candidates enriched, 1 insufficient-members, and 8 not-comparable.
- Verified the new transport on `noun.relation`: 9 direction jobs used 3 model invocations, 25 applicability jobs used 7 initial invocations plus 1 retry, and 17 rankings used 5 invocations.
- Exported `verb.emotion` category jobs and ran only `category:scope:verb.emotion:oewn-01765558-v:04327` with `gpt-5.6-luna`.
- Left the Luna output unimported for human review.

# Decisions

- Keep every item independently auditable even when several items share a model request.
- Treat process concurrency and batch size separately; the initial safe setting is 2-4 processes with 4 items per process.
- Keep proposal review independent and give the critic the complete registry even though generation uses a retrieved subset.
- Do not accept more than two directions from new bulk jobs.
- Do not import the first Luna classification automatically. Its `keep` decision appears plausible, but the name `Emotionally Affect` is awkward and the rationale describes emotional subclasses as if they were ordered semantic directions.
- Stop corpus generation after the requested single-item Luna verification.

# Files changed

- `docs/WORDNET_MAPPING_PLAN.md`
- `docs/MAPPING_RUNBOOK.md`
- `docs/DATA_PIPELINE.md`
- `docs/ARCHITECTURE.md`
- `src/main.rs`
- `src/db/mapping.rs`
- `data/curation/schemas/direction-output.schema.json`
- `scripts/codex-semantic-worker.py`
- `scripts/review-direction-proposals.py`
- `scripts/run-mapping-partitions.py`
- `taskmemory/2026-09-16T1331+0530-batch-optimization-and-luna-check.md`
- Local ignored state in `wordmap.sqlite3` and `.wordmap-work/`

# Validation performed

- `cargo test` passed all 22 tests after adding batch and compact-registry coverage.
- A real 9-item direction workload completed successfully in 3 batched model invocations.
- A real 25-item applicability workload completed with one batch retry and zero quarantine.
- A real 17-item ranking workload completed in 5 batched model invocations with zero quarantine.
- `noun.relation` has no unfinished jobs.
- The single Luna worker call completed successfully in about 13 seconds and produced strict schema-valid JSON.
- The Luna job remains `exported` with no imported output in SQLite.
- Run 3 remains inactive with zero validation errors.

# Known issues

- The fully fused category/direction/applicability/ranking contract is documented but not yet implemented; the completed first layer batches the existing stages and removes registry growth from direction payloads.
- Batched independent direction review and content-cache hits have code coverage through syntax/static checks but still need a real pending-proposal/cache-hit exercise.
- The other 21 `verb.emotion` category jobs are exported but have not been processed.
- The Luna sample should not be imported without accepting or correcting its category name and category rationale.
- Run 3 still has 4,484 unresolved candidate scopes and must remain inactive.

# Next useful task

Review the Luna classification against the supplied root and representatives. If accepted, either import it unchanged or regenerate/correct its naming; then compare Luna and GPT-5.5 on one controlled item before selecting the bulk model. After model selection, finish the fused semantic-map contract before resuming the remaining partitions.
