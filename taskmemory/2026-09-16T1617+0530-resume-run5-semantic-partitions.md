# Task

Resume the interrupted run-5 semantic jobs without duplicating completed model decisions, then process the next bounded WordNet partitions.

# What changed

- Recovered `verb.consumption`: its nine previously completed category outputs were already imported, and four stranded `running` jobs were reset and retried. The partition finished with 8 enriched and 5 not-comparable scopes.
- Completed `verb.competition` (7 enriched, 11 not comparable, 1 needs review), `noun.relation` (9 enriched, 10 not comparable, 1 insufficient members, 1 needs review), `verb.emotion` (8 enriched, 12 not comparable, 1 insufficient members, 1 needs review), `verb.perception` (13 enriched, 8 not comparable, 1 needs review), and `adj.pert` (9 enriched, 13 not comparable, 1 needs review).
- An interruption during `verb.emotion` applicability left 21 rows marked `running`. Confirmed no semantic processes remained, recovered and validated three completed output files, and retried only the other 18 jobs.
- Run 5 now has 141 terminal candidate scopes: 68 enriched, 64 not comparable, 4 insufficient members, and 5 needs review. There are 4,463 candidate scopes remaining and zero unfinished jobs.

# Decisions

- Kept run 5's `codex-runtime-selected` policy and four-item stateless batches with concurrency four. No new run or activation was performed.
- Preserved all existing succeeded results; failed batches were retried through the per-job ledger. No quarantined outputs were left behind.
- Stop at a partition boundary for a clean checkpoint. `verb.body` is the next smallest unresolved partition (27 candidate scopes, 422 synsets).

# Files changed

- `taskmemory/2026-09-16T1617+0530-resume-run5-semantic-partitions.md`
- Local ignored `wordmap.sqlite3` and `.wordmap-work/5/` generation state.

# Validation performed

- The orchestrator verified each completed partition has no remaining `candidate` scopes and no unfinished jobs.
- Queried the run-5 SQLite job ledger: zero statuses outside `succeeded` and `needs_review`.
- `cargo test`: 22 passed.
- `git diff --check`: passed.

# Known issues

- Run 5 remains staged, not activated; normal browsing still uses the prior active preview.
- Five candidate scopes are deliberately held as `needs_review`; semantic quality still requires corpus-level audit before activation.
- The documented fused semantic-map worker is not implemented; current processing uses four batched stages and independent novel-direction review.

# Next useful task

Continue run 5 with `scripts/run-mapping-partitions.py 5 --partition verb.body --concurrency 4 --batch-size 4`, then proceed by remaining partition size. Reconcile any interrupted `running` rows and preserve validated output files before resuming after a cancellation.
