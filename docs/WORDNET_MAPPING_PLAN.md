# WordNet Mapping Execution Plan

## Goal

Build a complete, restartable semantic-enrichment pipeline for the imported Open English WordNet corpus. The process must be executable in small, independently verifiable tasks using the Codex runtime model selected for the execution environment.

The result is not a generated description for every spelling. It is a versioned set of category bridges, applicable semantic directions, and relative rankings for WordNet **senses**, with an explicit terminal outcome for every candidate mapping unit.

The product invariant remains:

```text
word -> sense -> category -> inherited directions -> relative position -> neighbors
```

## Starting point

The local corpus database at the start of mapping run 2 contains:

| Item | Count |
| --- | ---: |
| Words | 127,311 |
| Senses | 185,154 |
| OEWN source senses | 185,129 |
| Synsets / source categories | 107,519 |
| Source relations | 234,810 |
| Source sense relations | 119,923 unique assertions |
| Categorized senses | 185,154 |
| Senses with directions | 25 |
| Senses with navigable neighbors | 25 |
| Hand-authored directions | 9 |

Lexical import and source-category coverage are complete. Semantic-direction coverage is still limited to the fixture data.

Sense-level OEWN relations are now retained and imported idempotently. These include derivations, antonyms, pertainyms and other useful links. They are especially important for adjectives and adverbs, which do not have the noun-like hypernym hierarchy needed to form useful comparison groups.

## Implementation status — 2026-09-16

Later on 2026-09-16, run 6 was forked from the unfinished run 5 so that the
502 successful Codex-runtime jobs and 26 review outcomes could be reused
without regeneration. Run 6 has a mixed-model manifest and per-job provenance:
inherited jobs name their Codex-runtime origin and new jobs name Gemini 3.8
Flash and provider. After an initial 27-job `verb.body` asynchronous batch
wave, new jobs switched to normal synchronous Gemini calls. Run 5's semantic
state is preserved for audit. See `MAPPING_RUNBOOK.md` for direct-call and
earlier-batch collection commands.

Phases 0–2 and the reusable mechanics for phases 3–6, 8 and 9 are implemented. The Rust pipeline now records immutable run metadata, profiles every source synset, exports bounded strict-JSON jobs, imports and quarantines outputs independently, merges ordinal rankings, validates a staged run, atomically activates it and rolls back by moving an active-run pointer.

Local run 2 is the first corpus run:

| Item | Result |
| --- | ---: |
| Source synsets accounted for | 107,519 / 107,519 |
| Candidate scopes | 4,604 |
| Synsets in candidate scopes | 80,554 |
| Deterministically insufficient synsets | 26,965 |
| First pilot | 30 `noun.feeling` categories processed |
| Pilot outcomes | 29 enriched, 1 not comparable |
| Pilot rankings | 43 rankings / 411 sense memberships |

Run 2 is validated and active as the first visible pilot. Its 165 bounded jobs completed without quarantine. The untouched corpus is explicitly held as `needs_review` rather than receiving invented mappings; broader processing must use a new generation run. No model API is called by the application itself. A human/Codex process may fill output directories, or `map worker` can invoke a configured executable. See `MAPPING_RUNBOOK.md`.

Run 3 is the legacy GPT-5.5 staged expansion run. Its pilot matrix covers seating furniture, epistemic-likelihood adverbs, both major senses of `bank`, a running-motion verb family, an adjective antonym cluster, and a derivational intentionality-adverb cluster. The first complete lexname batch, `adv.all`, has also been processed end to end: all 41 candidate components reached a terminal outcome, with 26 enriched and 15 marked not comparable. The adverb partition contributes 26 rankings over 124 source synsets and 280 sense IDs. Preserve it for audit, but do not continue it under a different runtime selection.

The next complete batch, `noun.motive`, processed 5 hierarchy candidates covering 40 synsets. Three categories were enriched with motivational polarity, compulsiveness, or approach orientation; two mixed or non-orderable candidates were marked not comparable. Nineteen synsets participate in its rankings, expanding to 32 sense IDs.

After that batch, run 3 contains 34 accepted categories, 36 directions, 36 rankings, 338 enriched synsets and 560 sense-level ranking memberships. It remains inactive while the larger lexname partitions are processed.

Run 4 is an unused, model-pinned preparation run retained for audit; it has no semantic model output. Run 5 is the profiled continuation run using the `codex-runtime-selected` policy and prompt version `wordmap-batched-v2`: all 107,519 source synsets are accounted for across 4,604 candidate scopes, and no semantic model jobs have run. Run 5 is the only target for further corpus generation; run 3 remains an immutable GPT-5.5 audit artifact.

## What receives a semantic map

Generation does not create a separate copied map for every spelling. A source synset is the initial semantic unit, while the user-visible unit remains a sense:

1. Representative synsets are used only to decide whether a candidate is coherent and which directions apply to it.
2. Applicability examines every synset in the accepted candidate, not just the representatives.
3. Ranking places only the synsets that are meaningfully comparable on that direction.
4. Import expands each ranked synset to every one of its member sense IDs, preserving equal rank for synonyms.
5. The word page assembles the map for the selected sense from its category path, inherited directions and ranking neighbors.

Consequently, polysemous spellings such as `bank` receive distinct maps per sense, while synonymous senses in one synset share a semantic position. A sense excluded from one direction may still participate in another. `not_comparable`, `insufficient_members` and `needs_review` are valid explicit outcomes; the pipeline must not force every lexical sense onto an invented scale.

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
6. Keep semantic scopes bounded: at most 24 representative synsets for category and direction decisions and at most 80 synsets in one whole-scope ranking job.
7. Cache every job by input hash, source version, algorithm version, prompt version, and Codex runtime-session identity. This prevents reuse across separately selected runtime sessions when no model ID is pinned.
8. A failed job is quarantined and retried independently. It never aborts the corpus run.
9. Every candidate unit ends as `enriched`, `not_comparable`, `insufficient_members`, or `needs_review`. Nothing silently disappears.

## Remaining-corpus optimized execution

Run 3 reached 103 terminal candidate scopes out of 4,604 before the remaining-corpus optimization began. The remaining 4,501 scopes cover 79,085 unresolved source synsets across 37 incomplete lexname partitions. Continuing the original four-call pipeline would require an estimated 18,000–21,000 additional semantic model requests because the same definitions are repeated during category, direction, applicability and ranking decisions.

The target execution path is one stateless **semantic-map job** per candidate scope. A semantic-map output contains:

1. the category decision;
2. zero, one or two useful directions;
3. applicability accounting for every supplied synset on each direction; and
4. tied relative-order groups for applicable synsets.

Novel directions remain provisional. They are independently reviewed against the complete direction registry before their stored applicability and ranking plan may be published. Fusing model inference does not weaken the trust boundary: every scope retains its own input hash, output, provenance, confidence, referential validation and retry status.

Small scopes are packed four to eight at a time into one fresh model request. Each item is still judged independently and written to its own output file. A malformed or missing item is retried from its individual job record; no conversation context is carried between batches.

The rollout is deliberately incremental:

- **Batch transport:** execute several existing same-stage jobs in one stateless request while preserving per-job files and hashes.
- **Registry retrieval:** provide the nine core directions plus the most lexically relevant registered directions, capped at 24. The independent direction critic receives the complete registry so retrieval cannot conceal a duplicate proposal.
- **Direction budget:** accept at most two strong directions for a category, preferring one defensible axis over several weak axes.
- **Fused semantic-map contract:** replace repeated stage payloads for untouched scopes with one category/direction/applicability/ranking output.
- **Deterministic fast paths:** resolve insufficient-member scopes, explicit numeric orderings, structurally incoherent scopes and exact direction reuse without a semantic call when the evidence is conclusive.
- **Content-addressed cache:** reuse equivalent semantic decisions across runs using a hash that excludes run-local envelope fields but includes source, algorithm, prompt and model versions.
- **Model selection:** use the Codex runtime model selected for the execution environment for bulk semantic jobs, novel-direction review, ambiguity handling and sampled quality audits. Workers must not pass `--model` or `--ignore-user-config`; the run manifest records the `codex-runtime-selected` policy rather than an asserted model ID.

Expected remaining workload after fusion is about 4,500 semantic-map items. Packing four to eight items per request reduces that to roughly 560–1,125 bulk model invocations plus batched direction reviews. The target is 50–70% fewer semantic tokens and four-to-eight-times lower wall-clock generation time without changing runtime application behavior.

Concurrency counts model processes, not individual items. Start with four processes and four items per process (up to 16 in-flight items), then raise process concurrency only after observing provider rate limits and malformed-batch frequency.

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
  applicability/input/
  applicability/output/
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

The model chooses from the canonical direction registry first. A new direction proposal is stored only in `mapping_direction_proposals` with `pending` status. It cannot create applicability or ranking jobs, and cannot appear in normal reads, until explicitly approved with `map review-direction`.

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
