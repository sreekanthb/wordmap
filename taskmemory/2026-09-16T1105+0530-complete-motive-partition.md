# Task

Explain the next WordNet mapping batch before execution, then process the selected partition end to end in staged generation run 3.

# What changed

- Audited remaining partition sizes and selected `noun.motive` as the smallest meaningful batch after `adv.all`.
- Processed all 5 hierarchy candidates covering 40 source synsets.
- Enriched 3 categories: rational motives, compulsive motives, and instinctive urges.
- Marked the ethical-motive and mixed motivational-force candidates `not_comparable` with explicit reasons.
- Proposed, reviewed, and approved motivational polarity, compulsiveness, and approach orientation.
- Evaluated all 28 synsets in accepted categories for direction applicability; 19 participate and 9 were excluded with reasons.
- Created 3 rankings over 19 source synsets, expanding them to 32 sense IDs.
- Updated the mapping plan and runbook with the completed checkpoint.

# Decisions

- Skipped `noun.Tops` as the immediate batch because its single top-level 51-synset catch-all would mostly test rejection rather than useful mapping.
- Did not place ethical doctrines or sources of conscience on a moral-value scale.
- Did not collapse external incitement and psychoanalytic cathexis into one invented activation scale.
- Ranked compulsive motives only by wording that directly indicates stronger loss of voluntary control, not by diagnosis, social judgment, or topic.
- Limited approach orientation to the explicitly defined abience/adience pair.
- Kept run 2 active; run 3 remains an invisible staged layer.

# Files changed

- `docs/WORDNET_MAPPING_PLAN.md`
- `docs/MAPPING_RUNBOOK.md`
- `taskmemory/2026-09-16T1105+0530-complete-motive-partition.md`
- Local ignored mapping state under `.wordmap-work/3/` and `wordmap.sqlite3`

# Validation performed

- All 5 category jobs succeeded.
- All 3 direction, applicability, and ranking jobs succeeded.
- No `noun.motive` candidate remains unfinished or in review.
- No pending motive direction proposal remains.
- Sample memberships place `disincentive` and `incentive` on opposite motivational poles, `abience` and `adience` on opposite approach poles, and explicit compulsions at the high compulsiveness group.
- Run 3 report: 34 generated categories, 36 directions, 36 rankings, 560 ranking memberships and zero validation errors.
- `cargo fmt --check` passed.
- `cargo test` passed all 18 tests.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- `git diff --check` passed.

# Known issues

- Run 3 still has 4,553 unprocessed candidate scopes and must remain inactive.
- The complete corpus will require repeated bounded batches; the remaining adjective and large noun partitions are substantially larger than this batch.
- Relative compulsiveness groups reflect only the supplied OEWN gloss wording and are replaceable generated assertions.

# Next useful task

Explain and process either the 5-candidate `verb.weather` partition as another small semantic audit or the 10-candidate `noun.shape` partition as the first larger physical-property batch.
