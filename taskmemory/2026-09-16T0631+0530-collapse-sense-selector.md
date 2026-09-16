# Task

Replace the wrapping `Choose a Meaning` chips with a compact collapsed sense control in the sense-context row, using semantic classification and part of speech as each row prefix.

# What changed

- Moved sense selection into the same header row as the clickable category breadcrumb.
- Replaced the separate part-of-speech/gloss control and wrapping meaning chips with one disclosure that is collapsed by default.
- Made the closed summary display semantic classification, part of speech, and selected gloss, for example `emotion · noun — a strong feeling of displeasure or hostility`.
- Made the expanded control display every meaning as a full-width selectable row.
- Added a selected-row check treatment and retained keyboard-accessible native buttons.
- Made selection close the existing disclosure before navigating to the selected sense URL.
- Added responsive stacking for narrow screens and preserved category-map part-of-speech styling.
- Updated the product, UI, and acceptance specifications to require classification prefixes and prohibit both searched-word and generated `Sense 1`, `Sense 2`, and `Sense 3` prefixes.

# Decisions

- The prefix is the semantic category immediately above the leaf sense category plus part of speech. This yields useful distinctions such as `emotion · noun`, `arouse · verb`, and `experience · verb`.
- The selector remains supporting context beside the breadcrumb so the Semantic Compass stays the dominant surface.
- Words with only one sense show the same compact word/POS/gloss presentation without an unnecessary disclosure menu.
- Meaning rows are native buttons with explicit accessible labels and `aria-current` on the selected sense.

# Files changed

- `web/app.js`
- `web/styles.css`
- `docs/UI_SPEC.md`
- `docs/PRODUCT_SPEC.md`
- `docs/ACCEPTANCE_TESTS.md`
- `taskmemory/2026-09-16T0631+0530-collapse-sense-selector.md`

# Validation performed

- `node --check web/app.js` passed after the final JavaScript changes.
- `cargo fmt --check` passed.
- `cargo test` passed all 13 tests.
- Checked modified files for trailing whitespace; none found.
- Visually verified the live anger page in the in-app browser at the fixture sense URL.
- Verified the control is collapsed on initial render and shows `EMOTION · NOUN` with the selected gloss.
- Expanded the control and verified six vertical selectable rows, including `EMOTION · NOUN`, `AROUSE · VERB`, and `EXPERIENCE · VERB` prefixes.
- Selected imported noun and verb meanings and verified that the URL, breadcrumb, selected summary, and Semantic Compass state update to the chosen sense.

# Known issues

- Several meanings can legitimately share the same classification and part-of-speech prefix; their source glosses are the distinguishing text.
- Most imported OEWN senses still have no generated directional map, so selecting those rows correctly shows the existing no-map state.

# Next useful task

Continue with Task 1 of `docs/WORDNET_MAPPING_PLAN.md`, or review the compact sense selector on a narrow viewport before broader UI work.
