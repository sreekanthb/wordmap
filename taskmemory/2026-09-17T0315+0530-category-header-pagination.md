# Task

Move category pagination beside the “Showing … words” range in the header and replace text buttons with angle icons.

# What changed

- Moved category page controls from below the tiles into the header beside the range count.
- Replaced visible Previous/Next labels with `<` and `>` while retaining accessible button names and endpoint disabled states.
- Adjusted desktop and mobile spacing and updated UI, README, and acceptance documentation.

# Decisions

- The range count provides enough page context, so the redundant “Page N of M” label was removed.
- Navigation still uses the existing category URLs and preserves run-preview context.

# Files changed

- `web/app.js`, `web/styles.css`
- `docs/UI_SPEC.md`, `docs/ACCEPTANCE_TESTS.md`, `docs/README.md`

# Validation performed

- `node --check web/app.js`
- `cargo test --quiet` (23 passed)
- `git diff --check`

# Known issues

- Browser automation is unavailable in this session; the header alignment has not been visually inspected.

# Next useful task

- Refresh a multipage category such as emotion and check the header controls at desktop and mobile widths.
