# Task

Show the complete sense meaning in the neighbor hover/focus panel that contains `Explore <word> →`.

# What changed

- Added `gloss` to directional-neighbor and semantic-relation API objects.
- Loaded the complete available neighbor gloss from `full_gloss`, falling back to `short_gloss` when necessary.
- Rendered the neighbor gloss as an untruncated paragraph inside the semantic-delta panel, above the explore action.
- Widened the detail panel to give complete meanings more readable line lengths while preserving narrow-screen bounds.
- Added database and HTTP API regression assertions for the fixture `fury` meaning.
- Updated the README, product, API, UI, and acceptance specifications.

# Decisions

- The meaning belongs in the existing semantic-delta panel; no second tooltip or modal is introduced.
- Neighbor meanings travel in the sense API payload, so hover/focus never triggers another HTTP request.
- `full_gloss` is preferred when available because the requirement is the complete meaning. Existing imported and fixture data safely falls back to `short_gloss`.
- Hover, keyboard focus, and touch preview all use the same panel-rendering path and therefore show identical meaning text.

# Files changed

- `src/domain.rs`
- `src/db/mod.rs`
- `src/app.rs`
- `web/app.js`
- `web/styles.css`
- `docs/README.md`
- `docs/PRODUCT_SPEC.md`
- `docs/API_SPEC.md`
- `docs/UI_SPEC.md`
- `docs/ACCEPTANCE_TESTS.md`
- `taskmemory/2026-09-16T0648+0530-show-neighbor-meaning-on-hover.md`

# Validation performed

- `cargo fmt --check` passed.
- `cargo test` passed all 14 tests, including the new neighbor-meaning API test.
- `cargo build` passed.
- `node --check web/app.js` passed.
- Checked all modified files for trailing whitespace; none found.
- Restarted the Rust preview server with the updated API.
- Visually verified the live anger Semantic Compass in the in-app browser.
- Verified the hover panel for `outrage` shows the complete fixture meaning, “shock and anger at a serious wrong”, with `Explore outrage →`.
- Verified the focus/live-region representation includes the complete meaning for other neighbors such as `bitterness`.

# Known issues

- Fixture meanings are intentionally concise. Long OEWN definitions wrap to multiple lines but are not truncated.
- Generated semantic-delta prose is still absent for most fixture edges; the direction label and complete target meaning remain available independently.

# Next useful task

Continue with Task 1 of `docs/WORDNET_MAPPING_PLAN.md`, or review the hover panel with an unusually long OEWN gloss on a narrow viewport.
