# UI Specification — Graph-First WordMap

## Product interaction

WordMap is not a dictionary page with lists of related words. The primary interface is a **semantic graph centered on the selected word sense**.

The user searches for a word once, then explores vocabulary by moving through named semantic directions. Each navigation action recenters the graph around the selected neighboring sense.

The intended feeling is:

```text
search → arrive at a word → look around → move in a semantic direction → recenter → continue exploring
```

The word page **is the map**. Do not create a separate graph screen and a separate detail screen.

## Technology constraints

Frontend remains:

```text
web/index.html
web/styles.css
web/app.js
```

Use only:

- HTML
- CSS
- vanilla JavaScript
- browser DOM APIs
- SVG for the semantic graph

Do not add:

- React/Vue/Svelte/etc.
- D3 as a requirement
- Node.js
- Canvas unless a later performance problem justifies it
- a force-directed layout

SVG is preferred because graph nodes, edges, labels, keyboard focus and click targets remain inspectable and accessible DOM elements.

---

# 1. Home / search state

The initial application state is deliberately minimal.

```text

                         WORDMAP

                 ┌──────────────────────┐
                 │ Search for a word…   │
                 └──────────────────────┘

```

Requirements:

- search box is the dominant element
- search box is visually centered on initial load
- focus it automatically when appropriate
- autocomplete from `/api/search`
- Enter opens the highlighted/exact word
- arrow keys move through suggestions
- Escape closes suggestions
- no graph is shown before a word is selected
- no chatbot prompt or natural-language question box

Optional subtitle:

```text
Explore words by semantic direction.
```

Do not add onboarding cards or dashboard chrome around the search state.

---

# 2. Transition into the map

After selecting a word:

1. URL becomes `/word/<word>` with a sense query parameter when needed.
2. Search control moves to / remains in a compact top bar.
3. The graph fills the main viewport beneath the top bar.
4. The selected sense becomes the focal node at the graph center.

Conceptually:

```text
┌─────────────────────────────────────────────────────────────┐
│ WORDMAP      [ Search WordMap…                         ]     │
├─────────────────────────────────────────────────────────────┤
│ Feeling › Emotion › Negative emotion › Anger                │
│                                                             │
│                         SEMANTIC MAP                        │
│                                                             │
│                            ...                              │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

The graph is the dominant surface. Definitions and metadata are supporting context, not the main content block.

---

# 3. Word map / Semantic Compass

## 3.1 Focal node

The selected sense is always represented by a visually dominant node near the center of the graph.

Example:

```text
                         [ ANGER ]
```

The focal node should contain:

- lemma/word
- optional compact part-of-speech indicator
- no long dictionary definition inside the node

The focal node is the stable reference point from which semantic directions radiate.

## 3.2 Semantic directions as graph axes

Directions are **named semantic axes**, not unlabeled graph edges.

Example around `anger`:

```text
                              MORE INTENSE
                                   ↑

                                 rage
                                   │
                                furious
                                   │
                                   │
         MORE PERSISTENT      [ ANGER ]       MORE INJUSTICE-BASED
              ←                    │                    →
         resentment                │              indignation
         bitterness                │                 outrage
                                   │
                               irritation
                                   │
                               annoyance
                                   ↓
                              LESS INTENSE
```

The actual directions come from semantic data. The frontend must not invent them.

## 3.3 Axis types

The renderer must support at least two direction forms.

### Bipolar / scalar axis

The focal word sits on an axis with meaningful opposite poles.

Example:

```text
LESS INTENSE  ←────────── [ANGER] ──────────→  MORE INTENSE
 irritation                                  fury
 annoyance                                   rage
```

### One-sided semantic direction

Some relations are best represented as movement away from the focal meaning in one semantic direction.

Example:

```text
[ANGER] ──────────→ indignation ──────────→ outrage
        more specifically tied to perceived injustice
```

Do not force all semantic relationships into symmetric axes.

## 3.4 Number of visible directions

The first viewport should remain legible.

Target:

- normally show 4–8 highest-value directions
- prefer fewer clear directions over a dense hairball
- if a sense has more directions, expose `More directions` or a compact direction selector
- never dump every relation into the graph at once

Direction selection should be deterministic for a given sense/data version so the map does not jump randomly between visits.

## 3.5 Node placement

Layout must be semantic and deterministic, not physics based.

For each visible direction:

- assign an angle/spoke around the focal node
- place the nearest semantic neighbor closest to the focal node
- place stronger/farther neighbors progressively farther along the same direction
- preserve ordering supplied by the backend
- avoid node/label overlap through simple collision adjustment

For a bipolar axis, render both poles on the same line through the focal node.

The graph must remain understandable even if exact geometric distance is only ordinal.

**Do not imply numeric precision unless the semantic data actually contains numeric coordinates.**

---

# 4. Semantic delta

A major WordMap interaction is explaining **what changed semantically between two neighboring words**.

Example:

```text
ANGER
  + greater intensity
  = FURY
```

or:

```text
ANGER
  + perceived unfairness / injustice
  = INDIGNATION
```

or:

```text
CHAIR
  + greater comfort
  + arm supports
  = ARMCHAIR
```

These are semantic explanations, not mathematical identities.

## Interaction

When a user hovers, focuses or taps a neighboring node/edge:

- emphasize the path from focal node to that neighbor
- de-emphasize unrelated graph elements
- show a compact semantic-delta popover/panel

Example:

```text
anger → indignation

Direction: injustice orientation
Change: anger specifically arising from perceived unfairness or wrongdoing
```

If backend data has no delta explanation, show only the direction label. Do not manufacture a client-side explanation.

---

# 5. Navigation / recentering

Clicking a neighboring word is the principal navigation action.

On click:

1. selected neighbor becomes the new focal sense
2. URL updates with `history.pushState`
3. fetch the new navigation payload
4. transition/recenter graph around the new sense
5. update breadcrumb and sense controls
6. preserve browser Back/Forward behavior

The user should experience this as **moving through the map**, not opening unrelated dictionary pages.

A short animated recenter is desirable:

- old focal node moves away/fades
- clicked neighbor moves toward the center
- new semantic axes/nodes appear around it

Keep animation around 150–350 ms and respect `prefers-reduced-motion`.

Do not make animation required for correctness.

---

# 6. Search bar on the word map

Once inside the map, search remains available in the top bar.

Example:

```text
┌──────────────────────────────────────────────────────┐
│ WORDMAP  [ anger                               🔍 ]   │
└──────────────────────────────────────────────────────┘
```

Requirements:

- autocomplete behaves exactly as on the home state
- searching another word recenters WordMap directly on the selected result
- search should not open a separate results page
- the graph remains the destination

---

# 7. Sense selection / polysemy

The graph represents **a word sense**, not an ambiguous spelling.

For polysemous words such as `bank`, expose a compact, collapsed sense control in the same sense-context row as the breadcrumb. Its closed summary shows the sense's semantic classification, part of speech, and gloss. Use the category immediately above the leaf sense category as the classification:

```text
[ financial institution · noun  a financial institution...    ⌄ ]
```

Expanding it shows one full-width selectable row per meaning:

```text
  financial institution · noun  a financial institution...
  slope · noun                  sloping land beside a river
  trust · verb                  rely or depend on
```

For `anger`, examples include `emotion · noun`, `arouse · verb` for “make angry”, and `experience · verb` for “become angry”. Do not prefix rows with the searched spelling or generated ordinal labels.

The control is collapsed by default. The current row is clearly selected. Every row is keyboard accessible and selecting one closes the control before navigation. Do not render meanings as a wrapping row of chips.

Changing sense:

- keeps the lemma/search state
- changes focal sense ID
- changes category breadcrumb
- redraws semantic directions and neighbors
- updates the URL, e.g. `/word/bank?sense=<id>`

Never merge unrelated senses into one graph.

---

# 8. Clickable breadcrumbs and category maps

Show the primary category path above the graph as lightweight map context.

Example:

```text
Mental state › Feeling › Emotion › Anger
```

For `chair`:

```text
Entity › Physical object › Artifact › Furniture › Seating furniture
```

The breadcrumb should explain **where in vocabulary space the focal sense belongs**.

It must not dominate the graph.

On a word page, append the selected focal word after the category path as the final breadcrumb segment. Mark it as the current page and render it as plain text, not as a link. Category segments remain clickable. If the final WordNet category has the same normalized label as the selected word, replace that category segment with the plain-text word instead of displaying the label twice or linking the word-shaped category.

Every category breadcrumb must be clickable and keyboard accessible. Clicking a category opens its category map in the same main map surface, with the search bar still available.

For example, clicking `emotion` from the `anger` page shows words across the emotion category, including descendant families such as anger, fear, joy, anxiety and love. The result must not be restricted to the focal word's family.

## Category map behavior

- Identify the selected category clearly as the map context and show its category breadcrumb.
- Show words belonging directly to the selected category or any of its subcategories as clickable map nodes.
- Display **at most 100 word nodes** in a category map. Apply this cap in the API as well as the renderer.
- Each word node retains a category-matching sense ID. Do not include unrelated meanings of a spelling merely because another meaning belongs to the category.
- Deduplicate the same sense reached through multiple category paths. Select broad/direct category members before increasingly deep descendants, then order by normalized word and stable sense ID within each category depth before applying the limit. This prevents an alphabetical cutoff from hiding major families such as fear or joy.
- Use a deterministic SVG category layout. Category membership does not imply a semantic direction, ranking, or numeric distance; do not invent these to arrange the words.
- Pack category words into compact, width-aware rings or bands around the category. Node spacing may vary with label width and collision avoidance; do not reserve equal-sized angular slots or large fixed gaps. Keep labels readable and clickable while using enough of the viewport to show many words at once.
- Clicking a word node opens its specific sense in the existing Semantic Compass, restoring ordinary directional word navigation.
- Clicking another breadcrumb category changes the category map and its displayed words.
- Update the URL to `/category/<category-id>` and preserve direct loading and browser Back/Forward between category and word maps.
- If more than 100 matching word nodes exist, show `Showing 100 of <total> words`. The total uses the same deduplicated sense-node count as the returned nodes.
- If the category has no matching words, show a clear empty state and retain search and breadcrumb navigation.
- On mobile, retain the category map, readable/tappable nodes, and panning as needed.

This is a required extension to the word-map UI. It supersedes the earlier statement that breadcrumb/category navigation was only a future possibility.

---

# 9. Supporting sense information

Do not turn the word map into a conventional dictionary article.

Provide compact supporting information outside or adjacent to the graph:

- a collapsed sense selector whose summary combines semantic classification, part of speech and short source gloss
- full-width selectable meaning rows when expanded
- source/provenance when useful

Long lexical metadata should be hidden behind a detail affordance.

The graph gets the majority of visual area.

---

# 10. Interaction states

## Hover/focus

For a neighbor node:

- enlarge/emphasize slightly
- highlight connecting axis/path
- show semantic delta
- show the neighbor sense's complete available gloss in the same detail panel as `Explore <word> →`; do not truncate the meaning
- preserve readable direction label

## Selected / focal

- focal node must be visually distinct
- focal word should remain readable at all zoom/layout sizes

## Loading

When navigating:

- retain current graph until new data is available when possible
- show subtle loading status in top bar or focal node
- do not cover the graph with a modal spinner

## Missing directions

If source sense exists but no semantic directions have been generated:

```text
No semantic map has been generated for this sense yet.
```

Show the word/gloss/category and keep search available.

Do not invent client-side neighbors.

## Unknown word

```text
No WordMap entry found for “xyz”.
```

Return focus to search.

---

# 11. Mobile / narrow viewport behavior

Do not replace the graph with a list merely because the screen is small.

On narrow screens:

- keep focal word centered
- show fewer directions at once (e.g. 3–4)
- allow pan/drag within the graph viewport if necessary
- provide a direction selector for hidden axes
- keep node labels large enough to tap
- search remains pinned/accessible at the top

Minimum interactive target should be approximately 44×44 CSS pixels where practical.

The map may use a larger virtual SVG viewBox than the physical viewport.

---

# 12. Keyboard and accessibility

SVG graph nodes must be keyboard reachable.

Requirements:

- neighbor nodes use interactive elements or equivalent accessible semantics
- Tab can move through visible neighbors
- Enter/Space navigates to focused neighbor
- focused node highlights the semantic path and delta just like hover
- graph has a concise accessible label describing focal word and number of directions
- do not use color alone to convey direction or selection
- respect reduced-motion preferences

A hidden/accessible textual summary of visible directions is acceptable for screen readers, but it must mirror the graph data rather than becoming the primary visual UI.

---

# 13. SVG implementation guidance

Recommended DOM shape:

```text
<div id="word-map-shell">
  <header>...</header>
  <div id="sense-context">...</div>
  <svg id="semantic-map" viewBox="...">
    <g class="axis-layer">...</g>
    <g class="edge-layer">...</g>
    <g class="node-layer">...</g>
    <g class="label-layer">...</g>
  </svg>
  <div id="semantic-delta" hidden>...</div>
</div>
```

Suggested vanilla-JS modules/functions within `app.js` (functions may remain in one file initially):

```text
renderHome()
renderWordMap(payload)
layoutSemanticCompass(payload, viewport)
renderAxes(layout)
renderNodes(layout)
renderSemanticDelta(edge)
navigateToSense(word, senseId)
handlePopState()
```

Keep layout calculation separate from SVG DOM mutation so it can be unit-tested with deterministic input/output.

---

# 14. Graph payload assumptions

The frontend needs data shaped conceptually like:

```json
{
  "word": "anger",
  "sense": {
    "id": "...",
    "gloss": "...",
    "part_of_speech": "noun"
  },
  "category_path": ["mental state", "feeling", "emotion", "anger"],
  "directions": [
    {
      "id": "intensity",
      "label": "Intensity",
      "low_label": "Less intense",
      "high_label": "More intense",
      "negative": [
        {"word": "irritation", "sense_id": "...", "rank": 1},
        {"word": "annoyance", "sense_id": "...", "rank": 2}
      ],
      "positive": [
        {"word": "fury", "sense_id": "...", "rank": 1, "delta": "greater intensity"},
        {"word": "rage", "sense_id": "...", "rank": 2, "delta": "much greater intensity and loss of control"}
      ]
    }
  ]
}
```

Exact API schema remains governed by `API_SPEC.md`; this section defines the UX information requirement.

---

# 15. Visual character

WordMap should look like a **semantic instrument / map**, not a social graph or AI demo.

Prefer:

- neutral background
- sharp typography
- thin axis lines
- restrained node shapes
- generous empty space
- clear hierarchy between focal word, neighbor words and direction labels
- minimal chrome

Avoid:

- force-directed bubbles floating randomly
- dozens of crossing edges
- rainbow category colors
- glowing AI gradients
- chatbot styling
- dashboard cards surrounding the graph
- flat synonym chips

The graph should feel stable enough that users can develop spatial intuition while moving through words.

---

# 16. Initial reference cases

The UI must be designed against more than one easy semantic family.

## Anger

Must demonstrate:

- intensity axis
- at least one non-intensity direction such as persistence or injustice-orientation
- semantic delta on neighbor hover/focus

## Chair

Must demonstrate category-specific directions, e.g.:

- comfort
- seating capacity
- height / form
- work/leisure orientation if data supports it

## Perhaps

Must demonstrate that abstract/function vocabulary can still be mapped, e.g. certainty/modality-related directions.

## Bank

Must demonstrate explicit sense switching and completely different maps per sense.

---

# 17. Definition of successful interaction

The design succeeds when a user can enter a word, look at the graph and immediately answer:

1. **What semantic directions can I move from here?**
2. **Which words lie further along each direction?**
3. **What meaning changes if I move to one of them?**
4. **Where does this sense sit in the broader category hierarchy?**

The core interaction is therefore:

```text
FOCAL SENSE
     ↓
NAMED SEMANTIC DIRECTIONS
     ↓
ORDERED NEIGHBORING SENSES
     ↓
SEMANTIC DELTA
     ↓
CLICK TO RECENTER
```

That loop is WordMap.
