# Task

Implement the VocabNav screenshot direction: rename the visible product, place meanings beside the Semantic Compass, and replace the category radial map with a paginated HTML/CSS bento grid.

# What changed

- Renamed the user-facing brand, page titles, and messages to VocabNav while retaining the existing Rust crate and routes.
- Kept the Semantic Compass as the main word-page surface and made selectable meanings a visible sidebar on desktop, stacking it responsively on smaller screens.
- Replaced the category SVG word layout with semantic HTML cards in a CSS bento grid. Each card links to its sense and displays the full available gloss.
- Added category pagination to the API and UI: 100 cards per page, with only Previous and Next controls. Invalid and out-of-range pages return structured errors.
- Updated the product, UI, API, and acceptance documentation for the new behavior.

# Decisions

- The rename is presentation-only; internal package names and routes remain stable.
- Category cards use source full gloss when available, falling back to short gloss.
- Pagination is scoped to the selected category and preserves run-preview context.

# Files changed

- `web/index.html`, `web/app.js`, `web/styles.css`
- `src/domain.rs`, `src/http.rs`, `src/db/mod.rs`, `src/db/category.rs`, `src/app.rs`, `src/error.rs`
- `docs/README.md`, `docs/PRODUCT_SPEC.md`, `docs/UI_SPEC.md`, `docs/API_SPEC.md`, `docs/ACCEPTANCE_TESTS.md`

# Validation performed

- `cargo build --quiet`
- `cargo test --quiet` (23 passed)
- `node --check web/app.js`
- `git diff --check`
- Verified the updated local server on port 3100 returns page 2 of the emotion category with 100 cards and correct page metadata; checked page 1, page 6, and out-of-range page 7 during implementation.

# Known issues

- Browser automation was unavailable in this session, so the layout needs a human visual check. The updated preview is on `http://127.0.0.1:3100`; port 3000 is occupied by an older server process.

# Next useful task

- Inspect the word and category pages in a browser at desktop and mobile widths, then adjust any spacing or overflow visible there.
