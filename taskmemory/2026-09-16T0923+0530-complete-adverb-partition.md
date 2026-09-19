# Task

Explain and execute the next WordNet mapping batch after the pilot matrix, using the first complete lexname partition in staged generation run 3.

# What changed

- Processed all 41 `adv.all` relation-component candidates through the category stage.
- Accepted 26 coherent comparison categories, including the 2 earlier adverb pilots, and marked 15 components `not_comparable` with explicit reasons.
- Generated or reused one named direction for each accepted category.
- Reused the registered `persistence` and `intensity` directions where their meanings matched.
- Reviewed and approved 22 novel direction proposals before downstream work was allowed.
- Evaluated every synset in each accepted category for direction applicability.
- Ranked 124 source synsets across 26 rankings, expanding them to 280 distinct sense IDs.
- Exercised stale-input protection when an earlier pilot output no longer matched its current job hash; regenerated only that output and completed with no quarantine.
- Updated the mapping plan and runbook with the completed partition checkpoint.

# Decisions

- Continued generation run 3 instead of starting a new run because it is the existing inactive expansion layer.
- Selected `adv.all` as the first full partition because its 41 small relation components provide a bounded audit before larger noun and verb partitions.
- Did not force near-synonym clusters or mixed relation components onto invented scales.
- Kept peripheral synsets in their accepted categories when appropriate but excluded them from directions their definitions did not support.
- Kept run 2 active; none of the run 3 batch is visible to ordinary application reads yet.

# Files changed

- `docs/WORDNET_MAPPING_PLAN.md`
- `docs/MAPPING_RUNBOOK.md`
- `taskmemory/2026-09-16T0923+0530-complete-adverb-partition.md`
- Local ignored mapping state under `.wordmap-work/3/` and `wordmap.sqlite3`

# Validation performed

- All 41 `adv.all` category jobs succeeded.
- All 26 direction, 26 applicability and 26 ranking jobs for enriched adverb candidates succeeded.
- No `adv.all` candidate remains in `candidate` or `needs_review` status.
- No pending adverb direction proposal remains.
- Sample generated memberships resolve `quickly` to speed, `hopefully` to hopefulness, `regularly` to regularity and `inarticulately` to articulateness.
- Run 3 report: 31 generated categories, 33 directions, 33 rankings, 528 ranking memberships and zero validation errors.
- `cargo fmt --check` passed.
- `cargo test` passed all 18 tests.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- `git diff --check` passed.

# Known issues

- Run 3 still has 4,558 unprocessed candidate scopes in other partitions and must remain inactive.
- The full-run job report still contains exported jobs from previously staged noun, verb and adjective partitions.
- Generated semantic judgments remain replaceable run-scoped data and will need spot audits as partition sizes grow.

# Next useful task

Choose the next smallest unprocessed lexname partition, process it end to end with the same terminal-outcome discipline, and compare its quarantine and not-comparable rates with `adv.all` before increasing batch size.
