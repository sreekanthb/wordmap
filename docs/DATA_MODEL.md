# Data Model

This is a logical schema. Codex may adapt names/types to Rust/SQLite conventions, but preserve the boundaries.

## Source lexical layer

### `words`

```text
id                INTEGER PRIMARY KEY
lemma             TEXT NOT NULL
normalized_lemma  TEXT NOT NULL
language          TEXT NOT NULL DEFAULT 'en'
```

Index `normalized_lemma`.

### `senses`

```text
id                 INTEGER PRIMARY KEY
source              TEXT NOT NULL
source_sense_id     TEXT NOT NULL UNIQUE
word_id             INTEGER NOT NULL
part_of_speech      TEXT
source_synset_id    TEXT
short_gloss         TEXT
full_gloss          TEXT
```

A WordNet "sense" and synset are not identical. Preserve source IDs and do not flatten them carelessly.

### `synsets`

Recommended if using WordNet semantics directly:

```text
id                 INTEGER PRIMARY KEY
source_synset_id   TEXT NOT NULL UNIQUE
part_of_speech     TEXT
lexname            TEXT
definition         TEXT
```

### `sense_synsets`

```text
sense_id
synset_id
```

If the imported lexical model makes `sense → one synset` guaranteed, this may be represented directly instead.

### `source_relations`

```text
id
from_synset_id
to_synset_id
relation_type
source
```

Preserve hypernym/hyponym and other useful WordNet relations.

### `source_sense_relations`

```text
from_sense_id
to_sense_id
relation_type
source
```

This is distinct from synset relations and retains OEWN lexical assertions such as derivation, antonym and pertainym.

## Semantic category layer

### `categories`

```text
id
slug                 TEXT UNIQUE NOT NULL
name                 TEXT NOT NULL
description          TEXT
```

### `category_edges`

```text
parent_category_id
child_category_id
relation_type         TEXT DEFAULT 'is-a'
```

Allow DAG semantics if needed, while exposing a primary breadcrumb path in the UI.

### `sense_categories`

```text
sense_id
category_id
assignment_type       TEXT   -- source/generated/manual
confidence            REAL
generation_run_id     INTEGER NULL
is_primary            INTEGER DEFAULT 0
```

## Direction layer

### `directions`

```text
id
slug
name
kind                   TEXT -- ordered|bipolar|typed
low_label               TEXT NULL
high_label              TEXT NULL
description             TEXT
```

Examples:

```text
intensity / ordered / weaker / stronger
formality / bipolar / informal / formal
```

### `category_directions`

```text
category_id
direction_id
inherit_to_children      INTEGER DEFAULT 1
priority                 INTEGER DEFAULT 0
confidence               REAL
generation_run_id        INTEGER NULL
```

### `direction_rankings`

Represents an ordered set of semantic positions for a category/direction context.

```text
id
category_id
direction_id
generation_run_id
```

### `direction_ranking_members`

```text
ranking_id
sense_id
rank_group               INTEGER NOT NULL
position_hint            REAL NULL
confidence               REAL
```

`rank_group` supports ties.

Example:

```text
annoyed     10
irritated   20
vexed       20
angry       30
furious     40
```

`position_hint` is optional computed/display data.

## Explicit semantic relations

### `semantic_relations`

```text
id
from_sense_id
to_sense_id
relation_type
confidence
generation_run_id
```

Use for non-scalar relations such as `opposite-of`, `used-for`, `caused-by`.

## Generation provenance

### `generation_runs`

```text
id
kind
model
prompt_version
started_at
completed_at
status
metadata_json
```

### `validation_results`

```text
id
entity_type
entity_id
validator
status
score
message
generation_run_id
created_at
```

## Mapping pipeline and publication overlay

Migration `002_mapping_pipeline.sql` adds a versioned generated layer without rewriting the source or fixture layers.

- `mapping_run_metadata` freezes source version/checksum, algorithm version, code revision and work directory.
- `mapping_jobs` is the authoritative resumable queue. Each job stores its stage, bounded input, SHA-256 input hash, output, attempts and error state.
- `mapping_candidates` and `mapping_synset_accounting` guarantee that every source synset has an explicit run outcome.
- `generated_categories` plus root/candidate/edge tables bridge accepted user-facing categories to source categories.
- `generated_directions` and `generated_category_directions` hold accepted run-scoped direction definitions and bindings.
- `mapping_direction_proposals` quarantines novel direction slugs until explicit approval or rejection.
- participant and rank-constraint tables retain applicability decisions and batch-local ordinal evidence.
- `generated_rankings` and `generated_ranking_members` are the active-query projection expanded from synsets to senses.
- `active_generation_runs` selects the single generated semantic layer visible to the application. Activation and rollback update this pointer; they do not copy or destroy generated rows.

Normal semantic reads combine source/manual assertions with only the selected active generated run. Staged, failed and superseded runs stay inspectable but cannot leak into the UI.

## Derived neighbor view

Directional neighbors can be derived from ranking membership rather than permanently duplicated.

For focal sense `S` and ranking `R`:

1. find S's `rank_group`
2. find previous N distinct groups
3. find next N distinct groups
4. return members grouped by direction side

This makes regeneration simpler.

## Search normalization

At minimum normalize:

- lowercase
- Unicode normalization where appropriate
- whitespace trimming

Do not aggressively stem user input; lexical lookup should preserve lemmas and distinguish meaningful forms.
