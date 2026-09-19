# Task

Refine Semantic Compass selection and branch geometry against the supplied visual reference.

# What changed

- Kept all directions, nodes, and labels visible when a neighboring word is hovered or focused.
- Changed each directional route from separately curved edge segments to one smooth SVG path that passes through its ordered word nodes.
- Applied the fan offset to node placement itself, so the dots sit on their own continuous curved route.
- Retained the reference hierarchy: the selected focal word is centered inside the purple circle; neighboring words remain small colored dot-and-label markers.
- Updated the UI specification to prohibit fading unrelated map content during selection.

# Decisions

- Hover/focus continues to show the semantic-delta panel and strengthen the selected route, because that is the requested word-inspection interaction; it no longer acts as a global dimming mode.
- Smooth path curvature is a deterministic display treatment and carries no semantic magnitude.

# Files changed

- `web/app.js`
- `web/styles.css`
- `docs/UI_SPEC.md`
- `taskmemory/2026-09-16T1444+0530-continuous-compass-selection.md`

# Validation performed

- `node --check web/app.js` passed.
- `cargo test` passed (22 tests).
- `git diff --check` passed.

# Known issues

- Browser automation remains unavailable in this session, so visual confirmation needs a refresh of the local preview.
- The interrupted `verb.consumption` semantic batch remains stopped. Four job rows are stale as `running`; nine completed category output files remain unimported.

# Next useful task

Inspect the updated Compass in the local preview. When semantic generation is resumed, reconcile the interrupted `verb.consumption` job rows before starting another partition.
