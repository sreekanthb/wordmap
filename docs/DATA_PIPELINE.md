# Data Pipeline

The execution-ready corpus plan, job contracts, quality gates, rollout order, and runtime-selected Codex task sequence are defined in `WORDNET_MAPPING_PLAN.md`. This file states the stable pipeline requirements; the mapping plan controls implementation order.

## Objective

Populate WordMap broadly from WordNet, then enrich it with category-specific semantic directions and rankings.

The pipeline must be resumable and inspectable.

The implementation is exposed through `wordmap map ...`; the operator sequence, file layout and external worker contract are in `MAPPING_RUNBOOK.md`. SQLite is the authoritative job ledger. Files below `.wordmap-work/` are disposable handoff copies and are intentionally ignored by Git.

## Phase 1 — import lexical source

Import WordNet/OEWN data into stable source tables.

Required minimum:

- lemmas
- senses
- synsets
- definitions/glosses
- part of speech
- hypernym/hyponym hierarchy
- lexical relations useful for navigation

Import both synset-level and sense-level source relations. Sense-level antonym, derivation, pertainym, participle, and related links are required to construct adjective/adverb comparison groups efficiently.

Preserve source IDs exactly.

After import, basic search and sense display must work without AI-generated data.

## Phase 2 — derive initial categories

Use WordNet hierarchy as the initial semantic backbone.

Do not ask an LLM to rebuild the taxonomy from zero.

Normalize overly fine-grained source hierarchy into user-facing categories only when needed.

When a stable user-facing category represents one or more known source subtrees, preserve both identities and connect them with explicit category edges. Open English WordNet uses a narrower `emotion` synset than ordinary product language: its `oewn-07495208-n` subtree includes anger, fear, anxiety, joy and love, while desire, disgust, shame, surprise, happiness and sadness begin at neighboring `noun.feeling` roots. The WordMap `emotion` category explicitly joins these source-backed family roots without including the entire `feeling` tree, which also contains bodily sensations. This makes the breadcrumb semantically broad while every included sense retains its exact source classification.

For each sense, derive or generate:

```text
primary category path
optional secondary category memberships
confidence
```

## Phase 3 — generate directions per category

Do not generate directions independently for every sense.

For a category, gather:

- category name/path
- definition
- representative member senses
- child categories

Ask the semantic generator to propose the small set of directions that actually distinguish members.

Output should be strict structured data.

Example:

```json
{
  "category": "emotion",
  "directions": [
    {
      "slug": "intensity",
      "kind": "ordered",
      "low_label": "weaker",
      "high_label": "stronger"
    },
    {
      "slug": "persistence",
      "kind": "ordered",
      "low_label": "more transient",
      "high_label": "more persistent"
    }
  ]
}
```

Deduplicate directions globally where meanings are equivalent.

New direction slugs are review proposals, not active definitions. Reusing a registered slug is imported immediately; inventing a slug puts the direction job into `needs_review` until an operator approves or rejects it.

Examples likely to collapse:

```text
strength / intensity / severity → intensity (depending on context)
certainty / confidence → possibly separate; do not merge blindly
```

## Phase 4 — rank category members on directions

For each category + direction:

1. choose relevant member senses
2. batch them
3. ask the model for an ordering or tied groups
4. validate references against known sense IDs
5. persist ranking

Applicability is a separate, bounded stage before ranking. Each supplied synset must be classified exactly once as included, excluded with a reason, or `needs_review`. Review items are held out of activation accounting rather than silently treated as rankable.

Prefer:

```text
A < B < [C,D] < E
```

over arbitrary 0–100 numbers.

## Phase 5 — compute word-page neighbors

No model call should be required for ordinary browsing.

Neighbors are derived from stored rankings and relations.

For a focal sense:

```text
resolve category ancestry
resolve inherited directions
find rankings containing focal sense
select nearest lower/higher groups
resolve display lemmas
```

## Phase 6 — validate automatically

Checks should include:

- unknown sense IDs
- duplicate direction slugs with incompatible definitions
- rankings where a sense appears twice
- impossible category cycles
- direction inheritance cycles
- rankings with too few members to be useful
- senses with no category
- categories with no members
- directions attached to categories but never used
- orphaned generation records

Semantic checks may also use a model critic, but deterministic checks come first.

## Phase 7 — coverage report

Generate a machine-readable and human-readable report:

```text
words imported
senses imported
senses categorized
senses with ≥1 direction
senses with ≥1 navigable neighbor
categories
directions
rankings
validation failures
```

Coverage is more important than hiding errors.

## Batch generation guidance

- Batch by category/direction, not by raw word.
- Use strict JSON schema output where model tooling permits.
- Cache completed batches.
- Record the model and prompt version.
- Retry malformed responses with bounded retries.
- Never let one generation failure abort the entire corpus.
- Emit failed batch manifests for reruns.
- Pack four to eight independent bounded items into one stateless provider request, while retaining one authoritative job row, input hash and output object per item.
- Cap ordinary categories at their best one or two directions.
- Retrieve a bounded relevant direction subset for generation, but compare novel proposals against the complete registry during independent review.
- For untouched full-corpus scopes, prefer the fused semantic-map contract described in `WORDNET_MAPPING_PLAN.md` so definitions are not resent across four model calls.

## Overnight-build principle

The first complete run may be semantically noisy.

The goal is:

```text
broad WordNet coverage
+
inspectable generated directions
+
functional navigation
```

not editorial perfection.
