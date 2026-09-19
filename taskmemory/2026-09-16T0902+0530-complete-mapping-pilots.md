# Task

Continue the staged whole-corpus WordNet mapping run, clarify whether maps are generated per word, and complete the remaining derivational-adverb pilot.

# What changed

- Completed the `adv.all` intentionality relation-component pilot in generation run 3.
- Added the `intentionality-adverbs-oewn` category over 10 source synsets.
- Proposed and explicitly approved the ordered `deliberateness` direction.
- Evaluated all 10 synsets for applicability; 8 participate and 2 peripheral expectation/memory senses were excluded with recorded reasons.
- Ranked the 8 participating synsets in four relative groups and expanded them to their member sense IDs.
- Documented that mapping is generated at synset level and exposed per sense, rather than duplicated per raw spelling.
- Recorded the completed pilot matrix and run 3 checkpoint in the mapping documentation.

# Decisions

- Representatives choose category and direction semantics; they are not the only mapped members.
- Every member of an accepted candidate must receive an applicability outcome for each direction.
- Polysemous spellings receive separate maps per sense. Synonyms in one synset share a rank position.
- `unexpectedly` in the observer-expectation sense and `forgetfully` were retained in the category but excluded from the deliberateness ranking because their definitions do not assert intent.
- Run 3 remains staged and inactive until lexname processing and validation are complete.

# Files changed

- `docs/WORDNET_MAPPING_PLAN.md`
- `docs/MAPPING_RUNBOOK.md`
- `taskmemory/2026-09-16T0902+0530-complete-mapping-pilots.md`
- Local ignored mapping state under `.wordmap-work/3/` and `wordmap.sqlite3`

# Validation performed

- Category, direction, applicability and ranking outputs imported without quarantine.
- Novel `deliberateness` direction passed the explicit review gate before downstream jobs were exported.
- Run 3 report after the pilot: 7 enriched candidates, 193 enriched synsets, 9 generated rankings, 287 sense-level ranking memberships and zero validation errors.
- `cargo fmt --check` passed.
- `cargo test` passed all 18 tests.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- `git diff --check` passed.

# Known issues

- Run 3 still has 4,597 unprocessed candidate scopes and is intentionally not activatable.
- Bulk lexname processing requires a configured semantic worker or reviewed bounded outputs; the Rust application itself does not call a model API.
- Exported jobs from prior pilot discovery remain cached in `.wordmap-work/3/` and can be resumed independently.

# Next useful task

Process the first full lexname partition in run 3 using the bounded worker/import/review loop, audit novel direction proposals, and measure acceptance, quarantine and exclusion rates before increasing batch size.
