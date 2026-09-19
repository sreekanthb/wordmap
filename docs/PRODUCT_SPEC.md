# Product Specification — VocabNav

## Product statement

VocabNav is an interactive map of vocabulary. It lets a person enter a word, choose the intended sense, understand where that sense sits in a semantic category, and explore nearby words by moving along explicit semantic directions.

The primary interaction is exploration, not question answering.

## Product problem

Traditional dictionaries are optimized for:

```text
known word → definition
```

Thesauri are optimized for:

```text
known word → flat synonym/antonym lists
```

VocabNav is optimized for:

```text
known word
   ↓
selected meaning
   ↓
semantic neighborhood
   ↓
move in a meaningful direction
   ↓
more appropriate / adjacent / contrasting vocabulary
```

Example:

```text
anger
  stronger → fury, rage
  weaker → irritation, annoyance
  longer-lasting → resentment
  more injustice-related → indignation, outrage
```

The direction itself is part of the answer.

## Core entities

### Word
A lexical spelling / lemma users search for.

### Sense
A distinct meaning of a word. Categories and directions attach to senses, not ambiguous surface words.

### Category
A semantic class containing senses and/or subcategories.

Examples:

```text
entity
  physical object
    artifact
      furniture
```

```text
mental state
  feeling
    emotion
```

### Direction
A named way meanings inside a category can vary.

Examples:

- intensity
- duration
- certainty
- formality
- specificity
- comfort
- portability
- speed
- directness
- arousal

### Directional position
The relative placement of senses along a direction.

Prefer:

```text
annoyed < irritated < angry < furious < enraged
```

over fake precision such as `furious = 0.9137`.

### Directional neighbor
A word/sense reachable by moving from the current sense along a direction.

## Category inheritance

Directions can be defined high in the taxonomy and inherited.

Example:

```text
PHYSICAL OBJECT
  size
  weight
  portability

    ↓

ARTIFACT
  function-specificity
  complexity

    ↓

FURNITURE
  comfort
  capacity
  seating ↔ surface
```

A chair may participate in applicable inherited directions from all three levels.

## Product flow

### 1. Home

The home page is intentionally sparse.

Primary element:

```text
[ Search for a word... ]
```

Typing should show matching lemmas/words.

Selecting a result navigates to `/word/<encoded-word>`.

### 2. Sense selection

Display a visible meanings panel beside the Semantic Compass on desktop, stacked below it on narrow screens. Each sense appears as a full-width selectable row with its classification, part of speech, and gloss; highlight the selected row. The classification is the category immediately above the leaf sense category.

Example for `bank`:

```text
[ financial institution · noun — a financial institution... ]
```

The selected sense controls the map.

### 3. Word page

The search box sits at the top and stays available throughout navigation.

Below it:

- word
- part of speech if useful
- short sense gloss
- category breadcrumb
- a graph-first Semantic Compass centered on the selected sense
- named semantic axes/directions radiating from the focus
- ordered neighboring senses placed along those directions
- semantic-delta explanation for transitions when available
- the complete hovered/focused neighbor-sense meaning in the same panel as its explore action

### 4. Navigation

Clicking a neighbor opens that neighbor as the new focal word/sense.

The user should feel that they are walking through language.

### 5. Category exploration through breadcrumbs

Clicking a category in the breadcrumb opens a map of the words under that category. For example, clicking `emotion` shows words in `emotion` and its descendant categories.

The category page displays a compact CSS bento-like wrap of up to **100 sense tiles per page**, ordered deterministically. Tiles fit their word labels; hover or keyboard focus reveals part of speech and the full meaning without stretching the layout. On touch, the first tap reveals the meaning and the second opens the category-matching sense. Senses are never duplicated through multiple paths. Previous and Next page through the entire category. Search remains available, and Back/Forward supports movement between word and category pages.

Category membership is sufficient to display a word here; semantic-direction enrichment is not a prerequisite for category browsing. See `UI_SPEC.md` section 8 for the interaction requirements.

## Direction presentation

A direction should be rendered as a named graph axis/spoke around the focal sense. The nearest semantic neighbor sits closest to the focal node and progressively farther words follow along the same direction. Bipolar dimensions may pass through the focal node with meaningful labels at both poles.

The primary visualization is the Semantic Compass described in `UI_SPEC.md`.

Flat related-word lists and unlabeled force-directed graphs lose the product's central value.

## Completeness target

Coverage should eventually include the complete chosen WordNet lexical universe, including obscure senses.

Generated semantic enrichment may contain errors. The system must allow regeneration and correction.

## Non-goals

VocabNav is not primarily:

- a chatbot
- a reverse dictionary
- a writing assistant
- an AI prompt box
- a conventional dictionary replacement
- a synonym list
- a generic knowledge-graph browser
- a force-directed embedding cloud

It may later support some of those capabilities, but they must not displace directional navigation.
