# Task

Combine Semantic Compass direction names and pole meanings into complete path-end labels.

# What changed

- Replaced the separate direction-name pill and pole caption with one colored pill at every visible path end.
- Generic pole labels now include their dimension, such as `Stronger intensity` and `Weaker intensity`.
- Already-complete semantic phrases remain concise, such as `More injustice specific` and `Less injustice specific`.
- Used the same combined label in neighbor accessibility text and the hover meaning panel.
- Documented the combined-label rule in the UI specification.

# Decisions

- Hyphens in path-end labels are normalized to spaces for the compact UI treatment.
- Every visible pole receives its own complete label, including both sides of a bipolar direction.
- Box styling, direction colors, path geometry, and hover behavior remain unchanged.

# Files changed

- `web/app.js`
- `web/styles.css`
- `docs/UI_SPEC.md`
- `taskmemory/2026-09-16T1457+0530-combine-compass-pole-labels.md`

# Validation performed

- `node --check web/app.js` passed.
- `cargo test` passed (22 tests).
- `git diff --check` passed.

# Known issues

- Browser automation remains unavailable in this session, so visual confirmation needs a refresh of the local preview.
- The interrupted `verb.consumption` semantic batch remains stopped. Four job rows are stale as `running`; nine completed category output files remain unimported.

# Next useful task

Review the combined labels across fixture and generated directions, then reconcile the interrupted semantic batch before resuming corpus generation.
