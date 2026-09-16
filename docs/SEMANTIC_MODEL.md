# Semantic Model

## Fundamental model

```text
WORD
  ↓ has
SENSE
  ↓ classified as
CATEGORY
  ↓ inherits / defines
DIRECTION
  ↓ orders / relates
SENSES
```

The atomic semantic unit is the **sense**, not the surface word.

## Why sense-first

The spelling `bank` has multiple meanings:

```text
bank#financial-institution
bank#river-edge
bank#rely
```

Those senses belong to different semantic regions and therefore expose different directions.

A raw `bank` node cannot have one meaningful coordinate system.

## Category hierarchy

A category can have one or more parent categories, although the initial implementation should prefer a primary hierarchical path when possible.

Example:

```text
entity
└── physical object
    └── artifact
        └── furniture
            ├── chair
            └── table
```

Example:

```text
state
└── mental state
    └── affective state
        └── emotion
            └── anger
```

Categories are semantic containers, not merely parts of speech.

## Directions

A direction describes a meaningful dimension or relation inside a semantic region.

### Ordered/scalar directions

Examples:

```text
low intensity ←────────→ high intensity
informal ←─────────────→ formal
uncertain ←────────────→ certain
transient ←────────────→ persistent
slow ←─────────────────→ fast
```

Store relative order where possible.

### Bipolar directions

Some directions have meaningful poles:

```text
seating ←──── furniture function ────→ surface
private ←──── visibility ────────────→ public
negative ←─── valence ──────────────→ positive
```

### Typed semantic relations

Some relationships are not well represented as scalar axes:

```text
is-a
part-of
used-for
caused-by
causes
requires
enables
opposite-of
```

These remain explicit graph relations.

WordMap's navigation UI can expose both kinds, but ordered semantic directions are the distinctive interaction.

## Direction inheritance

A sense receives applicable directions from its category ancestry.

Example:

```text
physical object
  dimensions: size, weight, portability

artifact
  dimensions: intended-function, complexity

furniture
  dimensions: comfort, capacity, seating-surface
```

`chair` may therefore be ranked on:

```text
size
weight
portability
intended-function
complexity
comfort
capacity
seating-surface
```

A direction may be inherited but marked non-applicable to a specific sense when necessary.

## Relative order representation

Prefer storing semantic order as comparisons or ordered groups.

Example:

```text
annoyed < irritated < angry < furious < enraged
```

Equivalent conceptual data:

```json
{
  "direction": "intensity",
  "ordered_senses": [
    "annoyed#emotion",
    "irritated#emotion",
    "angry#emotion",
    "furious#emotion",
    "enraged#emotion"
  ]
}
```

Ties/groups are allowed:

```text
annoyed < [irritated, vexed] < angry
```

If a numeric position is useful for layout, derive it from order and keep it explicitly marked as computed rather than lexicographic truth.

## Directional neighbors

For a focal sense, neighbors are derived from nearby positions in the same applicable direction.

Example:

```text
focus = angry
axis = intensity

left:
  irritated
  annoyed

right:
  furious
  enraged
```

The browser need not display the whole category. It should display enough neighbors to make movement useful.

## Generated semantic data

Every generated assertion should record:

- generator/model identifier
- generation timestamp
- confidence
- source prompt/version or generation-run ID
- optional validation status

Generated data is disposable. The lexical IDs are stable.

## Embeddings

Embeddings may be used internally for:

- candidate-neighbor generation
- clustering
- category proposal
- identifying likely axis participants
- anomaly detection

They are not the product data model.

Do not define WordMap as "nearest vectors".

## Example: anger

```text
sense:
  anger#noun-emotion

category path:
  state
  mental-state
  affective-state
  emotion
  negative-emotion
  anger-family

directions:
  intensity
  persistence
  arousal
  outward-expression
  injustice-orientation

intensity:
  annoyance < irritation < anger < fury < rage

persistence:
  flare-up < anger < resentment < bitterness

injustice-orientation:
  generic-anger < indignation < outrage
```

## Example: chair

```text
sense:
  chair#furniture

category path:
  entity
  physical-object
  artifact
  furniture
  seating-furniture

directions:
  comfort
  height
  capacity
  portability
  work-leisure
  upright-reclining

comfort:
  stool < chair < armchair < recliner

capacity:
  chair < loveseat < bench < sofa

upright-reclining:
  stool < chair < armchair < recliner
```

These examples are illustrative semantic structures, not canonical lexical claims.
