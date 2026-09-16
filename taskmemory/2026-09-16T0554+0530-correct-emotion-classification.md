# Task

Correct the emotion breadcrumb/category map so it displays emotional states across the whole emotion category rather than only words related to anger.

# What changed

- Diagnosed the visible limitation as incomplete classification data: the live database contained only 25 fixture senses, and all nine senses under the user-facing emotion category were in anger-family.
- Added the missing senses.source_synset_id index and temporary import-relation indexes that unblock efficient full-corpus finalization.
- Imported Open English WordNet 2025 into the live database: 127,311 source words, 185,129 source senses, 107,519 synsets/categories, 234,810 resolved relations, and zero unresolved relations.
- Connected the user-facing emotion category to explicit OEWN source-backed family roots for general emotion, desire, disgust, shame, surprise, happiness, and sadness.
- Kept the broader WordNet feeling tree out because it also contains bodily sensations that are not emotional states.
- Made these semantic bridges primary normalized breadcrumb parents. Imported emotion senses now use paths such as state > mental state > emotion > sadness while retaining original source IDs and source-taxonomy edges.
- Removed duplicate consecutive category names in displayed paths when the product category and source root share the same label.
- Changed category selection to prioritize broad/direct family members before deeper descendants, with normalized lemma and stable sense ID as deterministic tie-breakers. This prevents the 100-node cap from hiding major emotional families.
- Updated the category map footer and relevant product, API, pipeline, architecture, UI, acceptance, and preview documentation.

# Decisions

- This was principally a classification issue, not an SVG category-map bug. The API and UI were already returning all senses classified under the chosen subtree.
- The product meaning of emotion is intentionally broader than OEWN's single narrow emotion synset. Explicit bridges reconcile that difference without discarding the source taxonomy.
- The category endpoint still returns sense-specific nodes and retains the requested hard limit of 100. The live emotion category currently has 501 matching senses, so the map shows 100 of 501 with broad families first.
- Full lexical/category coverage is now imported. Generated directional rankings still exist only for the deterministic sample senses.

# Files changed

- migrations/001_initial.sql
- src/importer/mod.rs
- src/db/mod.rs
- src/db/category.rs
- web/app.js
- docs/README.md
- docs/DATA_PIPELINE.md
- docs/UI_SPEC.md
- docs/API_SPEC.md
- docs/ARCHITECTURE.md
- docs/ACCEPTANCE_TESTS.md
- wordmap.sqlite3
- taskmemory/2026-09-16T0554+0530-correct-emotion-classification.md

# Validation performed

- cargo test: 13 passed. Added coverage proving a source emotion subtree and separately rooted sadness family join the user-facing emotion category, while imported joy resolves through the normalized emotion breadcrumb.
- cargo build, cargo fmt --check, and node --check web/app.js passed.
- Re-imported OEWN three times during refinement; every run completed successfully with identical source counts and zero unresolved relations, confirming idempotency on the live database.
- Coverage reports 127,311 words, 185,154 total senses including fixtures, and 185,154 categorized senses.
- The live emotion API reports 501 matching senses, limit 100, truncated true, and exactly 100 returned nodes.
- Verified that the displayed 100 include anger, anxiety, desire, disgust, fear, happiness, joy, love, sadness, shame, and surprise.
- Chrome navigation from anger's emotion breadcrumb rendered the corrected 100-node map without JavaScript errors. Opening sadness returned the matching sense.
- The live sadness API breadcrumb is state > mental state > emotion > sadness.

# Known issues

- Directional semantic enrichment has not yet been generated across the imported OEWN corpus; imported senses without rankings show their category/gloss and the existing no-map state.
- Equivalent hand-authored fixture senses and OEWN source senses can both appear as separate sense nodes when both are members of emotion. They retain distinct provenance and IDs.
- The 100-node cap intentionally means the category map is a broad deterministic sample of all 501 classified emotion senses rather than a display of every node at once.

# Next useful task

Continue the remaining WordNet semantic enrichment process: generate or curate directions and rankings category by category while retaining the completed lexical import and corrected normalized categories.

The preview server is running at http://127.0.0.1:3000/category/emotion.
