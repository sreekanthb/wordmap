# Task

Merge the updated UI-direction handoff and convert the working WordMap frontend to the graph-first Semantic Compass.

# What changed

- Compared both handoff directories and merged every changed specification file.
- Replaced direction-card rendering with a deterministic vanilla-JavaScript SVG semantic graph.
- Centered the selected sense as the focal node and placed ordered neighbors along named semantic axes.
- Kept API nearest-first ordering and used ordinal radial distance without inventing numeric precision.
- Added hover and keyboard-focus path highlighting plus a semantic-delta panel that shows only backend-provided delta text when available.
- Made SVG neighbor nodes keyboard reachable and clickable, including Space-key navigation.
- Preserved URL updates, browser history and click-to-recenter navigation.
- Limited visible axes by viewport class and added a direction selector when more directions exist.
- Kept the graph as the primary mobile UI in a horizontally pannable SVG viewport.
- Added an accessible textual mirror of the visible graph for screen readers.

# Decisions

- The new handoff steers only UI/product presentation; the existing Rust API, schema, fixtures and WordNet importer remain intact.
- Layout uses fixed angles and deterministic ordinal spacing rather than a force simulation or external visualization library.
- The frontend does not fabricate semantic-delta prose when the API provides no delta field.
- The existing `/api/sense/:sense_id` response already contains sufficient direction, pole and neighbor ordering data for the initial compass.

# Files changed

- `AGENTS.md`
- `ACCEPTANCE_TESTS.md`
- `CODEX_START.md`
- `PRODUCT_SPEC.md`
- `README.md`
- `UI_SPEC.md`
- `web/index.html`
- `web/app.js`
- `web/styles.css`
- `taskmemory/2026-09-16T0448+0530-graph-first-ui-direction.md`

# Validation performed

- Confirmed all six changed handoff Markdown files matched the new handoff after merging.
- Ran `node --check web/app.js` as an optional syntax check; Node is not a product/runtime dependency.
- Ran `cargo fmt --check` successfully.
- Ran `cargo test`: 8 passed, 0 failed.
- Ran `cargo build` successfully.
- Confirmed no frontend framework, D3 dependency or direction-card renderer is present in the web implementation.

# Known issues

- No browser surface was available to Codex for screenshot-based visual QA.
- Current fixture/API payloads do not contain authored semantic-delta explanations, so the panel currently shows the direction name only.
- The interrupted full Open English WordNet import still needs the identified `source_synset_id` performance index before it is restarted.

# Next useful task

Visually inspect the compass for `anger`, `chair`, `perhaps` and both `bank` senses in a browser, adjust collision/label placement if needed, then finish the indexed Open English WordNet import.
