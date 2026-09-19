# Task

Make Semantic Compass path endings consistent with the supplied reference.

# What changed

- Removed the separate curved guide path that overlapped each word route with different geometry.
- Made each direction render as one continuous colored path through its ordered word nodes.
- Ended every path at its farthest displayed word box instead of extending it toward the direction label.
- Documented the path-ending rule in the UI specification.

# Decisions

- Direction labels remain outside the word route and do not determine its length.
- Existing box styling, direction colors, and hover/inspect behavior remain unchanged.

# Files changed

- `web/app.js`
- `web/styles.css`
- `docs/UI_SPEC.md`
- `taskmemory/2026-09-16T1453+0530-align-compass-path-ends.md`

# Validation performed

- `node --check web/app.js` passed.
- `cargo test` passed (22 tests).
- `git diff --check` passed.
- Confirmed no stale `fanPath`, `semantic-axis`, `endX`, or `endY` references remain.

# Known issues

- Browser automation remains unavailable in this session, so visual confirmation needs a refresh of the local preview.
- The interrupted `verb.consumption` semantic batch remains stopped. Four job rows are stale as `running`; nine completed category output files remain unimported.

# Next useful task

Inspect several word maps with different neighbor counts to confirm the farthest-node endings feel consistent before resuming semantic generation.
