# WordNet Mapping Execution Plan

## Goal

Build a complete, restartable semantic-enrichment pipeline for the imported Open English WordNet corpus. The process must be executable in small, independently verifiable tasks by a general coding model such as GPT-5.5.

The result is not a generated description for every spelling. It is a versioned set of category bridges, applicable semantic directions, and relative rankings for WordNet **senses**, with an explicit terminal outcome for every candidate mapping unit.

The product invariant remains:

```text
word -> sense -> category -> inherited directions -> relative position -> neighbors
```

## Starting point

The live database currently contains:

| Item | Count |
| --- | ---: |
| Words | 127,311 |
| Senses | 185,154 |
| OEWN source senses | 185,129 |
| Synsets / source categories | 107,519 |
| Source relations | 234,810 |
| Categorized senses | 185,154 |
| Senses with directions | 25 |
| Senses with navigable neighbors | 25 |
| Hand-authored directions | 9 |

Lexical import and source-category coverage are complete. Semantic-direction coverage is still limited to the fixture data.

One source-data gap must be fixed before enrichment begins: the OEWN file contains sense-level relations that the current importer does not retain. These include approximately 73,540 derivations, 7,988 antonyms, 7,372 pertainyms, and other useful links. They are especially important for adjectives and adverbs, which do not have the noun-like hypernym hierarchy needed to form useful comparison groups.

## Core strategy

Do deterministic work in Rust and use a model only for bounded semantic judgments.

```text
OEWN source data
    |
    v
deterministic profiles and candidate groups
    |
    v
small, strict JSON jobs for semantic decisions
    |
    v
Rust schema validation and referential checks
    |
    v
staged generation run
    |
    v
deterministic validation -> atomic activation
```

The model must never scan or write the SQLite database directly. It receives a self-contained job containing only allowed IDs and returns strict JSON. Rust validates and imports that output.

### Efficiency rules

1. Work at the synset level first. All lemmas belonging to one synset share its placement unless a later lexical exception is required.
2. Generate directions once per useful category, not once per sense.
3. Inherit directions down the category graph.
4. Rank only senses for which a direction is applicable. An emotion can have intensity; an institution does not automatically have every direction inherited from `physical object`.
5. Reuse WordNet hierarchy and relations for candidate generation. Do not ask the model to rediscover WordNet.
6. Keep batches small: at most 24 representative synsets for category and direction decisions, and at most 30 synsets in one ranking job.
7. Cache every job by input hash, source version, algorithm version, prompt version, and model ID.
8. A failed job is quarantined and retried independently. It never aborts the corpus run.
9. Every candidate unit ends as `enriched`, `not_comparable`, `insufficient_members`, or `needs_review`. Nothing silently disappears.

## Mapping units

The 107,519 source synsets are too fine-grained to treat as 107,519 user-facing categories. The pipeline creates two related kinds of work unit.

### Direction scope

A coherent category broad enough to own or inherit directions, such as `emotion`, `seating furniture`, or `epistemic modality`. A direction scope may bridge one source subtree or several explicit source roots. These become stable WordMap navigation categories.

### Ranking scope

A smaller comparison set within a direction scope. It contains senses that can reasonably be ordered together on one direction. A broad `emotion` scope can define `intensity`, while separate anger, fear, and happiness ranking scopes prevent nonsensical global ordering.

This distinction allows broad direction reuse without making the model rank hundreds of unrelated senses together.

## Candidate construction by part of speech

### Nouns and verbs

- Use hypernym and instance-hypernym subtrees.
- Precompute each synset's descendant synset count, descendant sense count, direct-child count, depth, lexname, and representative lemmas.
- Propose direction scopes at meaningful branch points.
- Recursively split large subtrees into ranking scopes, normally targeting 4-80 distinct synsets.
- Reject groups that contain only one semantic position, even if they contain many synonymous lemmas.

### Adjectives

- Build components from `similar`, `also`, `attribute`, antonym, participle, and pertainym relations.
- Keep antonyms as evidence for bipolar directions, not as proof that every member belongs in one scalar order.
- Use adjective heads and satellite clusters as candidate scopes.

### Adverbs

- Attach adverbs to adjective or noun scopes through pertainym and derivation relations where possible.
- Build small relation components for the remainder.
- Use `adv.all` only as a partitioning fallback; it is not a useful user-facing category by itself.

### Cross-part-of-speech links

- Preserve derivational relationships as typed semantic relations.
- Do not collapse noun, verb, adjective, and adverb senses into one sense.
- A generated category may contain multiple parts of speech when the semantic comparison is valid, but rankings remain sense-specific.

## Run and publication model

Before generating data, harden the current schema so incomplete output cannot leak into the UI.

### Required lifecycle

```text
preparing -> generating -> validating -> validated -> active
                                      \-> failed
active -> superseded
```

Source assertions are always visible. Manual fixture/curation assertions remain an active high-priority layer. Only generated assertions belonging to an active run are visible to normal word-page queries.

### Required schema behavior

- Add storage for source sense-level relations.
- Add a durable mapping-job table or equivalent manifest store with job ID, stage, subject ID, input hash, status, attempts, input JSON, output JSON, and error text.
- Make generated category edges, sense-category assignments, category-direction bindings, rankings, and semantic relations coexist safely across generation runs.
- Add an explicit active-run registry with precedence so activation and rollback are pointer changes, not destructive rewrites.
- Add provenance for generated category and direction definitions.
- Preserve the existing source and hand-authored data.
- Ensure all semantic read queries filter to source/manual data plus active generation runs.

The exact migration can adapt the current tables, but staging a second run must not conflict with the primary keys of the first run.

## Files and job layout

Use SQLite for job state and an ignored filesystem directory for model handoff files:

```text
.wordmap-work/<run-id>/
  manifest.json
  category/input/
  category/output/
  direction/input/
  direction/output/
  ranking/input/
  ranking/output/
  reports/
```

Accepted manual corrections belong in a small, version-controlled `data/curation/` area. Bulk generated output should not be committed.

Each input file contains one JSON object. Each output repeats `schemaVersion`, `runId`, `jobId`, `inputHash`, and all referenced source IDs. An importer rejects stale hashes, unknown IDs, duplicate IDs, extra fields, and invalid enum values.

## Model contracts

The model receives a complete task, a JSON schema, allowed IDs, and a short rubric. It returns JSON only.

### Category-decision output

```json
{
  "schemaVersion": 1,
  "runId": 2,
  "jobId": "category:noun.feeling:07495208",
  "inputHash": "sha256:...",
  "decision": "keep",
  "slug": "emotion",
  "name": "Emotion",
  "description": "A felt affective state.",
  "sourceRoots": ["oewn-07495208-n"],
  "parentSlug": "mental-state",
  "confidence": 0.9,
  "reason": "Members form a coherent user-facing semantic family."
}
```

Allowed decisions are `keep`, `merge`, `split`, `not_comparable`, and `needs_review`. A split may reference only child candidates included in the job.

### Direction-decision output

```json
{
  "schemaVersion": 1,
  "runId": 2,
  "jobId": "directions:emotion",
  "inputHash": "sha256:...",
  "directions": [
    {
      "slug": "intensity",
      "kind": "ordered",
      "lowLabel": "weaker",
      "highLabel": "stronger",
      "inheritToChildren": true,
      "confidence": 0.88
    }
  ],
  "rejectedRegistryDirections": ["size", "weight"]
}
```

The model chooses from the canonical direction registry first. A new direction proposal is quarantined for review until its slug and meaning are deduplicated.

### Ranking output

```json
{
  "schemaVersion": 1,
  "runId": 2,
  "jobId": "ranking:anger-family:intensity:01",
  "inputHash": "sha256:...",
  "directionSlug": "intensity",
  "orderedGroups": [
    ["oewn-synset-a"],
    ["oewn-synset-b", "oewn-synset-c"],
    ["oewn-synset-d"]
  ],
  "excluded": [
    {"synsetId": "oewn-synset-e", "reason": "not applicable"}
  ],
  "confidence": 0.82
}
```

The importer expands a ranked synset to its sense IDs and gives synonymous senses the same rank group. Numeric display positions are derived later; they are not model claims.

## End-to-end phases

### Phase 0 — freeze the baseline

Deliverables:

- Record the OEWN version, input checksum, database counts, and code revision in a generation manifest.
- Add regression fixtures for `anger`, `chair`, `perhaps`, `bank`, and broad `emotion` browsing.
- Add the active-run query rule before any generated data can be imported.

Gate:

- Re-importing the same OEWN file is idempotent.
- Existing fixture maps and category pages are unchanged.

### Phase 1 — complete source ingestion

Deliverables:

- Import `SenseRelation` records with exact source sense IDs and relation types.
- Report resolved and unresolved sense relations separately.
- Add indexes for relation traversal in both directions.
- Preserve current synset relations and category edges.

Gate:

- A second import yields identical counts.
- Antonym, derivation, pertainym, and participle test cases resolve to known senses.
- Unresolved relations are zero or explicitly reported with examples.

### Phase 2 — build deterministic profiles

Deliverables:

- A `map profile` command that computes source-graph statistics without a model.
- Stable candidate IDs derived from source IDs and algorithm version.
- Representative synsets selected by breadth: direct members and distinct child branches first, then normalized lemma order.
- Candidate manifests partitioned by part of speech and lexname.

Gate:

- Running profiling twice produces byte-identical manifests.
- No candidate references an unknown synset or sense.
- Every source synset appears in a candidate or an explicit terminal bucket.

### Phase 3 — normalize navigation categories

Deliverables:

- Export category jobs containing source roots, definitions, child summaries, counts, and no more than 24 representative synsets.
- Import validated `keep`, `merge`, `split`, or terminal decisions.
- Publish normalized categories as generated bridges over source roots, retaining source identity.
- Detect category cycles before staging.

Gate:

- The emotion bridge remains broad and does not regress to anger-only.
- Random samples from every POS have a readable primary path.
- No generated bridge creates a cycle or orphans source membership.

### Phase 4 — build the direction registry

Deliverables:

- Seed the registry with the nine existing directions.
- Export direction jobs per normalized direction scope.
- Prefer registry reuse; collect proposed new directions in a review queue.
- Store applicability, inheritance, confidence, and provenance.
- Permit a valid `no useful direction` result.

Gate:

- Equivalent names do not create duplicate directions.
- A direction has unambiguous low/high labels when ordered or bipolar.
- Each accepted direction has at least one plausible ranking scope.

### Phase 5 — select direction participants

Deliverables:

- Deterministically include strong evidence such as synonyms and known antonym endpoints.
- Export bounded applicability jobs for ambiguous members.
- Record excluded synsets and reasons.
- Collapse identical synsets before ranking.

Gate:

- Every candidate synset is included, excluded, or marked `needs_review`.
- No direction job silently treats all category members as applicable.

### Phase 6 — rank and merge

Deliverables:

- Rank up to 30 synsets per job.
- For larger scopes, use four to six stable anchor synsets in every batch.
- Merge batches as ordinal constraints, preserving ties.
- Reject cycles; do not guess how to repair contradictory model output.
- Expand accepted synset groups to sense-level ranking members.

Gate:

- Each ranking has at least two distinct rank groups.
- Every member belongs to the ranking category and appears once.
- Anchor order is consistent across all batches.
- Re-importing an output is idempotent.

### Phase 7 — derive semantic deltas and typed links

Deliverables:

- Derive low/high direction labels from the direction definition.
- Generate optional delta text only for adjacent displayed groups, never for all pairs.
- Copy reliable source relations such as antonym and derivation into typed navigation assertions with source provenance.

Gate:

- Ordinary browsing requires no model call.
- Missing delta prose does not hide a valid ranked neighbor.

### Phase 8 — validate the staged run

Run deterministic validation first:

- source IDs exist
- no category cycles
- no incompatible direction slug definitions
- no duplicate ranking member
- at least two rank groups per usable ranking
- no stale input hashes
- no orphan generation records
- active/manual precedence is deterministic
- every candidate has a terminal status
- word, category, and neighbor APIs resolve staged samples

Then run a small semantic audit:

- fixed probes: anger, chair, perhaps, bank, sadness, run, light, hard, quickly
- stratified random samples by POS, lexname, category size, confidence, and model batch
- all low-confidence and contradictory jobs

Gate:

- Zero structural errors.
- Semantic audit failures are corrected, explicitly waived, or held out of activation.

### Phase 9 — activate and measure

Deliverables:

- Activate the validated run in one transaction.
- Keep the prior active run available for rollback.
- Emit JSON and Markdown coverage reports.
- Compare the new run with the prior run before activation.

Report at least:

```text
source synsets accounted for
candidate direction scopes
enriched / not-comparable / insufficient / review scopes
senses with one or more applicable directions
senses with one or more navigable neighbors
rankings and ranking members
jobs passed / failed / retried
validation failures
coverage by POS and lexname
```

## Rollout order

Do not launch a corpus-wide run until all mechanics work on deliberately different pilots.

1. `emotion`: broad multi-root noun category and inherited directions.
2. `seating furniture`: concrete noun subtree with category-specific properties.
3. `epistemic modality`: adjective/adverb relations and certainty ordering.
4. `bank`: polysemy and strict sense separation.
5. One verb family such as motion or change.
6. One adjective cluster with an antonym-backed bipolar direction.
7. One adverb cluster linked through pertainym/derivation.
8. One complete lexname partition.
9. Remaining partitions, ordered by number of unresolved jobs.

After the pilots, run lexname partitions independently. A partition can be regenerated without invalidating completed partitions.

## Small implementation tasks for GPT-5.5

Execute these in order. Each task should touch one coherent area, run its listed checks, write task memory, and stop.

### Task 1 — versioned-run schema

- Add active-run and job-state storage.
- Make generated assertions coexist across runs.
- Update semantic reads to include only source/manual plus active runs.
- Test activation, superseding, and rollback with two tiny runs.

### Task 2 — sense-relation import

- Parse and store `SenseRelation` elements.
- Add counts and unresolved reporting to import stats.
- Test antonym, derivation, and pertainym examples plus idempotency.

### Task 3 — deterministic profiler

- Add category/synset profile types and queries.
- Add `map profile` and JSON manifest output.
- Golden-test deterministic output on a tiny fixture graph.

### Task 4 — candidate builder

- Implement the POS-specific grouping rules.
- Give every source synset a candidate or terminal bucket.
- Test hypernym DAGs, adjective components, adverb attachment, and cycles.

### Task 5 — job export/import framework

- Implement strict versioned JSON contracts and input hashing.
- Reject unknown IDs, stale output, duplicates, extra fields, and invalid status changes.
- Test restart after partial success and bounded retry behavior.

### Task 6 — normalized-category decisions

- Export/import category jobs only.
- Stage category bridges with provenance.
- Validate graph cycles and primary paths.
- Complete the emotion and furniture pilots, then stop.

### Task 7 — direction decisions

- Add registry reuse and quarantined proposal handling.
- Export/import direction jobs only.
- Validate labels, kinds, inheritance, and plausible ranking scopes.

### Task 8 — ranking engine

- Add applicability jobs, ranking jobs, anchor merging, and cycle rejection.
- Expand synset ranks to sense ranks.
- Verify neighbor ordering through the existing API.

### Task 9 — validation and reports

- Add structural validators and terminal-accounting checks.
- Extend coverage by POS, lexname, status, and active run.
- Produce both JSON and Markdown reports.

### Task 10 — activation command

- Add atomic validate-and-activate behavior.
- Add rollback to the prior active run.
- Prove an incomplete or invalid run cannot affect normal browsing.

### Task 11 — seven pilots

- Process the rollout pilots in order.
- Record prompts, outputs, corrections, timings, and failure modes.
- Freeze prompt version 1 only after all seven pass.

### Task 12 — corpus run

- Process one lexname partition at a time.
- Retry only failed jobs.
- Audit low-confidence output and coverage gaps.
- Activate only after all partitions have a terminal outcome and validation passes.

## Per-task handoff template

Every coding or data-generation task given to a model should include this exact structure:

```text
Objective:
One concrete result.

Read first:
Exact files and no unrelated repository scan.

Inputs:
Exact commands, IDs, or manifest paths.

Allowed changes:
Exact modules/tables/output directory.

Do not change:
Product invariants, source IDs, UI behavior, unrelated files.

Acceptance:
Exact commands and expected properties.

Stop condition:
Write task memory and stop after acceptance passes.
```

This keeps the work bounded enough for GPT-5.5 and makes failures diagnosable.

## Completion criteria

The mapping process is complete when:

- the complete OEWN source import is reproducible and includes sense relations;
- every source synset is accounted for by a candidate or an explicit terminal status;
- every generated assertion has run, model, prompt, confidence, and source provenance;
- all active rankings pass structural validation;
- all comparison-eligible mapping units are enriched or explicitly held for review;
- word-page navigation requires no live model call;
- coverage reports expose gaps instead of hiding them;
- the active generated layer can be replaced or rolled back without re-importing OEWN or modifying application code.

Not every WordNet sense needs a scalar direction. Proper names, unique entities, and groups with no meaningful contrast can legitimately end as `not_comparable` or `insufficient_members`. Complete processing means every unit has an inspected, reproducible outcome—not that meaningless directions were invented to inflate coverage.
