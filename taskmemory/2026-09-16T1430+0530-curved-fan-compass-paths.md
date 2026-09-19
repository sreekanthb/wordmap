# Task

Replace straight/vertical Semantic Compass axes with curved fan-blade paths.

# What changed

- Added deterministic quadratic Bézier paths for every semantic branch.
- Kept ordered neighbor nodes in the backend-provided sequence while bending each branch as a single fan blade from the focal word.
- Converted the faint direction guides and the stronger node-to-node path segments to the same curved geometry.
- Documented the curved fan layout in `UI_SPEC.md` and clarified that curvature is visual rather than semantic data.

# Decisions

- Path curvature uses only the stable visible-direction order and side index, so it does not imply a magnitude, new relationship, or different rank.
- A bipolar direction still has its two meaningful poles, each on its own curved branch.
- The interrupted semantic batch remains stopped: no batch-runner or Codex-worker process is active.

# Files changed

- `web/app.js`
- `web/styles.css`
- `docs/UI_SPEC.md`
- `taskmemory/2026-09-16T1430+0530-curved-fan-compass-paths.md`

# Validation performed

- `node --check web/app.js` passed.
- `git diff --check` passed.
- Process inspection confirmed no active `run-mapping-partitions`, semantic worker, or `codex exec` process.

# Known issues

- Browser automation is unavailable in this session, so desktop/mobile visual review requires refreshing the existing local preview.
- Four `verb.consumption` category jobs remain marked `running` after interruption; nine completed category output files are present but not imported.

# Next useful task

Inspect the curved fan map on the local `anger` page, then reconcile the interrupted `verb.consumption` job rows before resuming semantic generation.
