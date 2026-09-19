# Task

Remove pill styling from Semantic Compass axis labels.

# What changed

- Replaced each direction pill group with a plain SVG text label.
- Removed axis-label backgrounds, borders, and rounded shapes.
- Preserved combined labels such as `Stronger intensity` and `More injustice specific`.
- Kept direction-matched text color and active-path emphasis.
- Updated the UI specification to require plain axis text.

# Decisions

- Axis labels remain outside the farthest word box and retain collision-aware layout space.
- Word-box styling, path geometry, colors, and hover/inspect behavior remain unchanged.

# Files changed

- `web/app.js`
- `web/styles.css`
- `docs/UI_SPEC.md`
- `taskmemory/2026-09-16T1459+0530-plain-compass-axis-labels.md`

# Validation performed

- `node --check web/app.js` passed.
- `cargo test` passed (22 tests).
- `git diff --check` passed.
- Confirmed no `axis-pill` or `pillWidth` implementation references remain.

# Known issues

- Browser automation remains unavailable in this session, so visual confirmation needs a refresh of the local preview.
- The interrupted `verb.consumption` semantic batch remains stopped. Four job rows are stale as `running`; nine completed category output files remain unimported.

# Next useful task

Review the plain axis-label spacing across maps with short and long direction names before resuming semantic generation.
