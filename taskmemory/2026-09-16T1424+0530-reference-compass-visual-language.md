# Task

Apply the supplied semantic-map, logo and direction-pill visual references to the WordMap interface, without adding graph icons.

# What changed

- Rebuilt the WordMap lockup as a compact navy connected-node SVG mark with the `Navigate Vocabulary` tagline.
- Replaced rectangular semantic neighbor chips with small color-matched circular nodes and adjacent word labels.
- Changed the focal sense to a dominant purple circle.
- Added deterministic per-direction color themes for paths, node dots, hover emphasis and rounded direction pills.
- Restyled the direction chooser as a soft purple outline pill.
- Kept the category map’s rectangular membership nodes intentionally distinct because category membership is not a directional path.
- Removed the previous duplicate home-page subtitle so `Navigate Vocabulary` is the sole logo tagline.
- Updated `UI_SPEC.md` to capture the visual direction and the no-icons-in-map decision.

# Decisions

- Color distinguishes visible paths but labels, layout and hover path emphasis retain the semantic meaning; color is not the only cue.
- Direction colors are deterministic from known direction IDs with a stable fallback palette for generated directions.
- SVG is used only for the supplied logo mark; semantic-map direction pills intentionally omit icons as requested.
- Interrupted `verb.consumption` processing was stopped. Nine category outputs completed but are not imported yet; four category jobs remain marked `running` and `verb.competition` was not started. The next operator should reconcile those running jobs before resuming semantic generation.

# Files changed

- `web/index.html`
- `web/styles.css`
- `web/app.js`
- `docs/UI_SPEC.md`
- `taskmemory/2026-09-16T1424+0530-reference-compass-visual-language.md`
- Local ignored WordNet work state in `wordmap.sqlite3` and `.wordmap-work/5/`

# Validation performed

- `node --check web/app.js` passed.
- `cargo test` passed all 22 tests.
- The local preview could not be newly bound because an existing process already owns port 3000.
- Browser automation was unavailable in this session, so visual verification should be completed in the running local browser before the next UI iteration.

# Known issues

- The current port-3000 preview may be an earlier server process and may require a refresh/restart to load the new static assets.
- Four interrupted `verb.consumption` category jobs are still marked `running`; no incomplete output was imported.

# Next useful task

Refresh the local `anger` word page and inspect the new compass at desktop and mobile widths. Then reconcile the interrupted `verb.consumption` job records before resuming run 5.
