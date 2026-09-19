# Task

Restore the previous box-shaped nodes in the Semantic Compass without changing hover behavior.

# What changed

- Replaced circular focal and neighboring semantic-map nodes with rounded rectangular boxes.
- Retained the direction-specific color palette for branch paths, direction pills, and neighbor-box outlines/backgrounds.
- Kept the continuous curved branch paths and all hover/focus inspection behavior unchanged.

# Decisions

- The semantic map uses compact rounded boxes for word nodes; category-map styling remains independent.
- Hover/focus still reveals the semantic-delta panel and strengthens the selected branch without fading unrelated content.

# Files changed

- `web/app.js`
- `web/styles.css`
- `docs/UI_SPEC.md`
- `taskmemory/2026-09-16T1447+0530-restore-compass-box-nodes.md`

# Validation performed

- `node --check web/app.js` passed.
- `cargo test` passed (22 tests).
- `git diff --check` passed.

# Known issues

- Browser automation remains unavailable in this session, so visual confirmation needs a refresh of the local preview.
- The interrupted `verb.consumption` semantic batch remains stopped. Four job rows are stale as `running`; nine completed category output files remain unimported.

# Next useful task

Inspect the updated box-node Compass in the local preview. When semantic generation is resumed, reconcile the interrupted `verb.consumption` job rows before starting another partition.
