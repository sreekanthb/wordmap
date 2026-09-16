# Task

Implement the documented clickable breadcrumb/category maps with a 100-word-node limit, then stop.

# What changed

- All category breadcrumbs now link to `/category/<slug>` and support keyboard activation and normal modified-link behavior.
- Added `GET /api/category/<slug>` with category metadata, breadcrumb path, matching sense nodes, total count, limit, and truncation state.
- Category membership includes direct and descendant assignments. Recursive UNION safely handles repeated paths and descendant cycles; distinct sense IDs are counted once before stable sorting and SQL LIMIT 100.
- Added a deterministic SVG category map: category at the center, alphabetically arranged word nodes on collision-adjusted rings, matching gloss on hover/focus, and click/Enter/Space navigation to the exact sense.
- Both API and UI enforce a maximum of 100 nodes. Truncated maps display the matching total; empty and unknown categories have distinct states.
- Shared centered/pannable map viewport behavior between category maps and the existing Semantic Compass. Kept mobile panning, touch navigation, readable targets, and Back/Forward/direct URLs.
- Category loads use the existing latest-request guard so stale responses cannot replace a newer route.
- Sense loading now falls back to a non-primary category assignment when no primary assignment exists, allowing categorized senses without enrichment to open from category maps.
- Updated preview, API ID, and architecture documentation.

# Decisions

- Public category IDs are the stable slugs already returned in breadcrumbs; internal SQLite IDs are not exposed.
- Category maps require only membership data. Their rings express alphabetical placement and do not imply semantic distance or generated directions.
- Separate category query logic lives in src/db/category.rs. No schema changes, dependencies, or full dataset import were needed.
- Large maps remain scrollable with focusable nodes rather than shrinking every tap target to fit the viewport.
- Stop after this feature; remaining WordNet work is still reserved for the user's model switch.

# Files changed

- src/domain.rs
- src/error.rs
- src/db/mod.rs
- src/db/category.rs
- src/http.rs
- src/app.rs
- web/app.js
- web/styles.css
- docs/README.md
- docs/API_SPEC.md
- docs/ARCHITECTURE.md
- taskmemory/2026-09-16T0527+0530-implement-category-maps.md

# Validation performed

- cargo fmt --check, cargo test (12 passed), and cargo build passed.
- Added backend tests for descendant membership, bank sense separation, DAG deduplication, descendant-cycle termination, empty versus unknown categories, the 100-node limit with accurate totals, deterministic order including same-lemma sense ties, and opening senses without primary category/enrichment.
- API tests verify category JSON, structured category_not_found 404, fixed limit despite a larger query parameter, and direct category route HTML fallback.
- node --check web/app.js passed as an optional developer check; Node is not an application requirement.
- Chrome browser verification passed: keyboard breadcrumb activation, emotion's nine descendant sample senses, word/sense navigation, parent category links, search from a category, Back/Forward, direct reload, bank's financial sense, unknown categories, mobile centering and 44px targets, panning/Center map, and touch-to-sense navigation.
- Synthetic browser-only payload checks passed for an over-cap 105-node response rendered as exactly 100, accurate truncation text, deterministic collision-free placement, offscreen keyboard focus, and an empty category. No synthetic records were added to the live database.
- Re-ran the existing compass browser smoke checks after extracting shared viewport controls; all passed with no JavaScript errors.
- Visually inspected desktop emotion, mobile emotion, and a 100-node category screenshot.

# Known issues

- Full WordNet import/enrichment remains pending and was not advanced by this task.
- Counts refer to category-matching sense nodes, as specified; two matching meanings of one spelling can appear as separate nodes, distinguished by their gloss and sense-specific destination.
- Larger maps require panning to reach outer rings. Nodes remain keyboard reachable.

# Next useful task

User review: http://127.0.0.1:3000/category/emotion, or click a breadcrumb from any sample word page. Stop here until the user's next instruction.

The updated preview server is running on 127.0.0.1:3000. Restart if needed with cargo run -- serve from the repository root.
