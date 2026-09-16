# Task

Document the user's new requirement: clickable category breadcrumbs should open a map of words under that category, limited to 100 words. The user requested documentation in this turn.

# What changed

- Replaced the deferred category-navigation note in UI_SPEC.md section 8 with required clickable breadcrumb/category map behavior.
- Added category exploration to PRODUCT_SPEC.md.
- Specified the category API response, subtree membership, deterministic selection, and backend 100-node cap.
- Added acceptance criteria and a README note identifying this extension as documented but not implemented.

# Decisions

- Clicking emotion includes words assigned directly to emotion and to its descendant categories, so the existing anger-family fixture can appear.
- The map is capped at 100 word nodes, each tied to a matching sense. Multiple category paths to the same sense are deduplicated; unrelated senses sharing the same spelling are excluded.
- Clicking a word node returns to its specific Semantic Compass. Category routes preserve search and browser history.
- Category browsing works with category membership alone; it does not require generated directional enrichment.
- This task changes documentation only. Breadcrumb links and the category endpoint remain to be implemented.

# Files changed

- docs/UI_SPEC.md
- docs/PRODUCT_SPEC.md
- docs/API_SPEC.md
- docs/ACCEPTANCE_TESTS.md
- docs/README.md
- taskmemory/2026-09-16T0517+0530-category-breadcrumb-requirement.md

# Validation performed

- Cross-checked the UI, product, API, and acceptance requirements for matching category-subtree scope and the 100-node cap.
- Removed superseded optional/future category-navigation wording.
- No code changed; the previous UI task's successful build and tests remain the latest runtime validation.

# Known issues

- This category-browsing feature is specified but not implemented.
- WordNet dataset work remains paused for the user's model switch, as recorded in the preceding task memory.

# Next useful task

When implementation is requested, add the category lookup endpoint and clickable breadcrumb/category map flow using these updated specifications. Preserve the completed sense-centered UI and the 100-node limit.
