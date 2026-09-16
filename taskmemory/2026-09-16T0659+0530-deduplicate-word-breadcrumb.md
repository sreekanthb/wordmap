# Task

Fix repeated word/category labels in word-page breadcrumbs and prevent the selected word from behaving like a category link.

# What changed

- Detect when the final category label normalizes to the selected word.
- Replace that repeated leaf-category link with the single non-clickable current-word segment.
- Preserve distinct category segments and their navigation.
- Clarified the behavior in the UI specification and acceptance tests.

# Decisions

- Label comparison is case-insensitive and treats spaces, hyphens, and underscores consistently.
- Only the final repeated category is suppressed; no other category-path information is changed.

# Files changed

- `web/app.js`
- `docs/UI_SPEC.md`
- `docs/ACCEPTANCE_TESTS.md`
- `taskmemory/2026-09-16T0659+0530-deduplicate-word-breadcrumb.md`

# Validation performed

- `node --check web/app.js`
- `cargo fmt --check`
- `cargo test` (14 passed)
- `cargo build`
- Restarted the local preview server so its embedded web assets include the fix.
- Verified `overbid?sense=oewn-overbid__2.40.01..` in the browser: the path ends `bid › overbid`, with `bid` as a category link and one plain-text `overbid`.

# Known issues

- None for this correction.

# Next useful task

Continue WordNet mapping and semantic-direction enrichment.
