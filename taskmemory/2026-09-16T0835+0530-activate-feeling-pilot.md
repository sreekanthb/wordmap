# Task

Continue mapping run 2 from its 30 exported `noun.feeling` category jobs, complete the pilot through ranking, and publish a small visible WordMap snapshot before broader corpus work.

# What changed

- Completed and imported 30 reviewed category decisions under the broad `emotion` category.
- Reused four canonical directions: intensity, persistence, certainty and injustice orientation.
- Marked psychological complexes `not_comparable` rather than inventing a scalar direction.
- Completed 62 applicability jobs with explicit included/excluded accounting.
- Completed 43 ordinal ranking jobs with ties and categorical exclusions; all imported without quarantine.
- Added `map hold <run-id> --except-partition <partition>` for explicitly holding unprocessed partitions before publishing an immutable pilot.
- Held 4,574 untouched candidates / 80,157 synsets as `needs_review` and preserved their reason.
- Validated and activated run 2.
- Fixed per-run reports so warnings are not counted as validation errors.
- Updated the runbook, architecture, acceptance tests and current mapping status.
- Replaced the stale localhost server with the updated build on port 3000.

# Decisions

- Preserved the 30 source-backed feeling families as separate categories; broad merging would make later rankings incoherent.
- Reused registered directions wherever possible and proposed no new direction slugs in this pilot.
- Included a sense in a ranking only where its lexical meaning encoded a stable ordinal position; type-only senses were excluded with provenance.
- Published the pilot only after every non-pilot candidate was transparently held. Run 2 is now immutable; broader work belongs in a new run.

# Files changed

- `src/db/mapping.rs`
- `src/main.rs`
- `docs/README.md`
- `docs/WORDNET_MAPPING_PLAN.md`
- `docs/MAPPING_RUNBOOK.md`
- `docs/ARCHITECTURE.md`
- `docs/ACCEPTANCE_TESTS.md`
- local ignored `.wordmap-work/2/` category, direction, applicability and ranking outputs
- local ignored `wordmap.sqlite3`

# Validation performed

- 30/30 category jobs completed and imported; zero quarantined or review jobs.
- 30/30 direction jobs completed and imported; zero quarantined or review jobs.
- 62/62 applicability jobs completed and imported; zero quarantined or review jobs.
- 43/43 ranking jobs completed and imported; zero quarantined jobs.
- `map validate 2` — validated, zero errors, 107,519/107,519 synsets accounted for.
- `map activate 2` — run 2 active.
- Live API check for `oewn-anger__1.12.00..` returned the generated Anger category plus intensity, persistence and injustice-orientation neighbors.
- Live category check for `anger` returned 38 sense-specific words.
- Coverage now reports 393 senses with directions and navigable neighbors, up from 25 fixture senses.
- `cargo test` — 18 passed after adding the pilot-hold test.
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo build`
- `node --check web/app.js`
- `git diff --check`

# Known issues

- The remaining 80,157 comparison-candidate synsets are intentionally held for later reviewed runs; they are not enriched by run 2.
- Generated delta prose is still absent; ordered direction labels and complete neighbor glosses remain available.
- The in-app browser automation surface was unavailable in this session, so live verification used the localhost JSON APIs. The server is running at `http://127.0.0.1:3000` for manual UI review.

# Next useful task

Start a new full-corpus run, carry forward or reproduce the validated `noun.feeling` pilot, and process the remaining rollout pilots before expanding lexname by lexname. The next semantic pilot should be seating furniture from `noun.artifact`.
