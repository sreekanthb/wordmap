# Acceptance Tests

These tests define the behavior required before calling the handoff task complete.

## Build / runtime

- `cargo build` succeeds.
- `cargo test` succeeds.
- Application runs with one documented command.
- No Node.js runtime is required.
- Frontend uses no JS framework.

## Home page

1. Opening `/` displays a prominent search box.
2. Search box receives focus or is immediately usable.
3. Typing `ang` returns matching word suggestions.
4. Choosing `anger` navigates to the word page.

## Search-to-word transition

1. Search box is centered/dominant on home.
2. On the word page the search box is at the top.
3. Search remains usable from the word page.
4. Searching another word from the word page replaces the focal word without requiring a separate navigation screen.

## Word page

For `anger` test fixture/generated data, show:

- word
- gloss/sense
- category breadcrumb
- graph-first Semantic Compass centered on the selected sense
- at least one named semantic direction/axis
- directional neighbor nodes on one or both sides/spokes

No direction-card-only UI, flat "related words" implementation, or force-directed embedding cloud is accepted as a substitute.

## Directional navigation

Given fixture:

```text
annoyance < irritation < anger < fury < rage
```

when `anger` is focal:

- weaker side includes `irritation` and `annoyance`
- stronger side includes `fury` and `rage`
- nearest neighbors appear closest to the focus in UI/API ordering

Clicking `fury` must recenter the Semantic Compass on the fury sense and update browser history/URL.

## Graph UX

For the `anger` fixture:

- `anger` is the focal graph node
- semantic directions are visibly named
- nearest neighbors are closer to the focal node than farther-ranked neighbors
- layout is deterministic for the same payload/viewport class
- hover or keyboard focus on a neighbor highlights its path/direction
- when delta data exists, the UI shows the semantic change (for example `greater intensity`)
- the hover/focus panel containing `Explore <word> →` shows that neighbor sense's complete available gloss without truncation
- graph is implemented without a frontend framework or force-directed layout library
- SVG nodes are keyboard reachable

On narrow screens, WordMap must remain graph-first; it may reduce visible directions or expose a direction selector rather than replacing the graph with a simple list.

## Polysemy

Search `bank`.

The user must be able to distinguish at least:

- financial institution sense
- river-edge sense

The sense control is collapsed by default in the sense-context row. Its summary is prefixed with the semantic classification immediately above the leaf sense category and its part of speech, not the searched spelling or a generated `Sense 1`, `Sense 2` or `Sense 3` label. On the anger page this includes `emotion · noun`, `arouse · verb` for “make angry”, and `experience · verb` for “become angry”. Expanding it renders every meaning as a full-width selectable row rather than wrapping chips. Selecting a row closes the control, changes the selected sense and updates the URL.

Changing sense changes category/navigation data.

Do not attach one shared semantic map to the raw spelling `bank`.

## Clickable breadcrumbs and category maps

1. From the `anger` word page, clicking or keyboard-activating `emotion` opens `/category/<emotion-id>` and displays a category map.
2. The map includes words assigned directly to `emotion` and across descendant emotion families (for example anger, fear, joy, anxiety and love); it excludes unrelated category senses and is not limited to the focal anger family.
3. Every displayed word node is clickable and opens its category-matching sense in the Semantic Compass.
4. A category with fewer than 100 matching sense nodes shows all of them. A category with more than 100 returns and renders exactly 100, with an accurate truncated-count indicator.
5. The 100-node maximum is enforced by both the category API and the renderer, including on mobile.
6. Multiple category paths to the same sense do not duplicate its node. The same category/data version selects the same nodes, prioritizing broad category families before deep descendants and using normalized word/stable sense ID as deterministic tie-breakers.
7. Categorized senses without generated semantic directions can still appear in the category map.
8. Direct category URLs and browser Back/Forward restore the correct category or word/sense view. Search remains usable throughout.
9. An existing category with no words shows an empty state. An unknown category returns a structured `category_not_found` error.
10. Category nodes use a compact, width-aware deterministic layout. Buttons may have variable spacing and must avoid overlap; the renderer must not waste the viewport on equal angular slots or large fixed ring gaps.
11. A word page breadcrumb ends with the selected focal word as an emphasized, non-clickable current-page segment. All preceding category segments remain clickable. When the leaf category repeats the selected word, the breadcrumb displays that label only once and the single occurrence is not clickable.

## Category inheritance

Given categories:

```text
physical object
  direction: portability

artifact
  child of physical object

furniture
  child of artifact
```

A furniture sense should receive `portability` unless explicitly marked non-applicable.

Test inheritance in Rust domain logic independently of HTTP rendering.

## WordNet import

After a full source import:

- source sense IDs are preserved
- lemmas are searchable
- glosses are retrievable
- duplicate imports are idempotent or fail safely with a documented reset/upsert strategy

## Generated semantic data

- generation run metadata is stored
- malformed generated IDs are rejected
- a failed category batch does not abort unrelated batches
- generated enrichment can be deleted/regenerated without deleting source WordNet records

## Coverage report

A command/report can state at minimum:

```text
word count
sense count
categorized sense count
sense count with directions
sense count with navigable neighbors
category count
direction count
validation-error count
```

## Browser behavior

- Back returns to the previously visited word/sense.
- Forward restores it.
- Directly opening `/word/anger` renders the word page.
- Directly opening `/word/bank?sense=<valid-id>` renders the selected sense.

## Representative semantic tests

Before a large generation run, manually inspect at least:

- `anger` — emotion/intensity behavior
- `chair` — furniture/category-specific behavior
- `perhaps` — modality/certainty/function-word behavior
- `bank` — polysemy
- `run` — high-polysemy verb behavior
- `however` — discourse/contrast behavior

The system must not only work on nouns and emotions.
