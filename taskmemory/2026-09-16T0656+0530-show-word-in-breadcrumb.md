# Task

Show the selected word at the end of the word-page breadcrumb without making it clickable.

# What changed

- Appended the focal sense's word to the category breadcrumb on word pages.
- Rendered the word as emphasized plain text with `aria-current="page"`.
- Kept every preceding category segment clickable.
- Documented the breadcrumb behavior and added an acceptance criterion.

# Decisions

- Category pages retain their existing clickable category breadcrumbs.
- The final word reflects the selected sense rather than only the raw search input.

# Files changed

- `web/app.js`
- `web/styles.css`
- `docs/UI_SPEC.md`
- `docs/ACCEPTANCE_TESTS.md`
- `taskmemory/2026-09-16T0656+0530-show-word-in-breadcrumb.md`

# Validation performed

- `node --check web/app.js`
- `cargo fmt --check`
- `cargo test` (14 passed)
- `cargo build`
- Visually inspected the requested `raise` sense in the local browser.
- Confirmed through the accessibility tree that category segments are links and `raise` is plain text.

# Known issues

- None for this change.

# Next useful task

Continue WordNet mapping and semantic-direction enrichment.
