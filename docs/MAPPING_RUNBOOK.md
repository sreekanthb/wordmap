# Mapping Runbook

This is the executable path from an imported OEWN file to a visible generated WordMap layer. Run commands from the repository root. `wordmap.sqlite3` and `.wordmap-work/` are local build state and are not committed.

## 1. Import and freeze a run

```sh
cargo run -- import-wordnet data/english-wordnet-2025.xml.gz
cargo run -- map start \
  --source data/english-wordnet-2025.xml.gz \
  --prompt-version wordmap-batched-v2 \
  --algorithm-version wordmap-profile-v1
cargo run -- map profile <run-id>
```

`start` records the source checksum/version, prompt, algorithm and Git revision. Semantic workers use the Codex runtime model selected for the execution environment; WordMap does not pass a model ID or override Codex user configuration. The manifest records this policy as `codex-runtime-selected`. `profile` performs deterministic POS-specific grouping and must account for every source synset as either a candidate or `insufficient_members`.

## 2. Process one partition through all stages

Start with a pilot instead of the whole corpus:

```sh
cargo run -- map export <run-id> category --partition noun.feeling
# create category/output/*.json
cargo run -- map import <run-id> category

cargo run -- map export <run-id> direction --partition noun.feeling
# create direction/output/*.json
cargo run -- map import <run-id> direction

cargo run -- map export <run-id> applicability --partition noun.feeling
# create applicability/output/*.json
cargo run -- map import <run-id> applicability

cargo run -- map export <run-id> ranking --partition noun.feeling
# create ranking/output/*.json
cargo run -- map import <run-id> ranking
```

Each input file is a self-contained task with an exact task statement, allowed IDs and an `inputHash`. Output types reject unknown JSON fields. Every referenced item must come from that input and every supplied item must be accounted for exactly once.

The import report separates successful, quarantined and review results. Fix or regenerate only the affected output file; completed jobs remain cached by hash.

## 3. Optional automated worker

Instead of manually filling output directories, configure any executable that implements:

```text
worker <absolute-input-json-path> <absolute-output-json-path>
```

Then run:

```sh
cargo run -- map worker <run-id> <stage> --command /absolute/path/to/worker --limit 100
cargo run -- map import <run-id> <stage> --partition noun.shape
```

Use `--partition <lexname>` during corpus processing so the worker cannot consume previously exported jobs from another partition:

```sh
cargo run -- map worker <run-id> <stage> \
  --partition noun.shape \
  --command /absolute/path/to/worker \
  --limit 50 \
  --concurrency 4 \
  --batch-size 4
```

`--concurrency` runs independent worker processes in parallel. `--batch-size` passes that many input/output path pairs to each worker invocation. With concurrency 4 and batch size 4, at most 16 independently validated items are in flight. Batch items must all belong to the requested stage. Keep both values low enough for the configured model provider's context and rate limits.

The executable receives positional input/output pairs:

```text
worker <input-1> <output-1> [<input-2> <output-2> ...]
```

It writes exactly one strict output object to each output path and must not edit SQLite. A legacy worker remains compatible with the default batch size of 1. Failed executions are recorded per job and do not stop unrelated work. API credentials, provider selection, retries and spending limits belong to the worker configuration, not WordMap.

The included stateless Codex worker supports batches of up to eight items and inherits the Codex runtime's selected model. The remaining-corpus orchestrator defaults to four-item batches:

```sh
scripts/run-mapping-partitions.py <run-id> \
  --partition noun.relation \
  --concurrency 4 \
  --batch-size 4
```

Completed results are imported after every worker attempt, so successful jobs are not regenerated during retry. Direction inputs contain a bounded relevant registry subset; independent proposal review still compares novel directions with the complete registry.

## 4. Review novel directions

A model should reuse `directionRegistry` entries when their meaning matches. A novel slug is quarantined and no downstream jobs are exported for it until review:

```sh
cargo run -- map review-direction <run-id> <category-slug> <direction-slug> approve
# or
cargo run -- map review-direction <run-id> <category-slug> <direction-slug> reject
```

Approval publishes the run-scoped definition and category binding. Rejection retains an auditable proposal row but does not expose it. If all proposals for a category are rejected and no registered direction was accepted, that category becomes `not_comparable`.

## 5. Validate, inspect and publish

For a deliberately limited first pilot, hold every unprocessed partition explicitly before validation:

```sh
cargo run -- map hold <run-id> --except-partition noun.feeling
```

This converts still-unprocessed candidates outside the pilot to auditable `needs_review` outcomes. It is intended only for publishing a small immutable preview. Do not resume generation into that run after activation; start a new run for broader corpus coverage.

```sh
cargo run -- map report <run-id>
cargo run -- map validate <run-id>
cargo run -- map activate <run-id>
cargo run -- coverage
```

Validation requires complete source-synset accounting, no unfinished jobs, no unresolved candidate scopes, no category cycles and no unusable rankings. `activate` refuses any run that is not already `validated`. Ordinary application reads change only after activation.

Rollback is a pointer operation:

```sh
cargo run -- map rollback
```

## 6. Corpus staging order

Complete and inspect these pilots first: emotion, seating furniture, epistemic modality, bank/polysemy, one verb family, one adjective antonym cluster and one derivational adverb cluster. Then process one lexname partition at a time. A complete run is one in which every candidate is `enriched`, `not_comparable`, `insufficient_members` or deliberately held as `needs_review`; it does not invent directions for incomparable material.

The pilot matrix was completed in local runs 2 and 3 on 2026-09-16. Run 2 remains the active preview. Runs 3 and 4 are model-pinned expansion attempts retained for audit. Run 5 is the profiled `codex-runtime-selected` continuation run, now preserved for audit. Run 6 forks its 502 successful jobs and 26 review outcomes, and is the target for new Gemini batches. Its mixed-model policy is backed by per-job provenance; do not relabel individual job outputs as if one model produced the entire run.

## Preview a staged run without activation

Append `?run=3` to a word page, for example `/word/eat?run=3`, to inspect run 3's
stored categories and directional rankings. The run selector follows search results,
sense changes, breadcrumb categories, and neighbor navigation. A preview notice
identifies the incomplete run and links back to the active map. Ordinary URLs
continue to read run 2; run 5 and all run metadata are unchanged. The equivalent
API requests accept `run=3` on `/api/word`, `/api/sense`, and `/api/category`.
Unprocessed senses still have their source classification but no generated compass.

## Compare a cheaper API model without changing a mapping run

The GLM Flash comparison described below was stopped at user direction after
early schema/JSON failures. Do not resume its 40-job sweep unless explicitly
requested. Its existing outputs remain under `.wordmap-work/model-eval/` for
audit; they were never imported into a mapping run.

`scripts/compare-semantic-models.py` replays a deterministic sample of already
completed run-5 jobs against OpenRouter, then compares each answer with the
stored Codex-runtime answer. It reads `.wordmap-work/5/{stage}/input` and
`output`; it never imports model responses or changes SQLite. The stored
answer is a **reference, not ground truth**: review semantic disagreements by
reading the paired baseline and candidate output before deciding which is
better. The checks cover the checked-in JSON output contract, exact job
envelope, and supplied-ID accounting. They do not replace `map import` or a
human semantic-quality review.

Preview the exact jobs and call count for free:

```sh
python3 -B scripts/compare-semantic-models.py --per-stage 10
```

To run the 40-job GLM Flash pilot (10 jobs from each of the four stages), set
`OPENROUTER_API_KEY` in your shell, then explicitly authorize billable calls:

```sh
python3 -B scripts/compare-semantic-models.py --per-stage 10 --execute
```

The runner defaults to three jobs per stage, makes no network request without
`--execute`, and resumes completed jobs in `.wordmap-work/model-eval/`.
`summary.json` reports validity, token usage/cost when provided by OpenRouter,
and mean stage agreement. Each job JSON includes the stored baseline, model
answer, errors, and disagreement details. Agreement is measured as category
decision match, direction outcome/slug overlap, applicability included-set
overlap, and ranking pairwise order agreement among shared members. A high
score is not proof that both answers are correct. API keys are read only from
the environment and never written to the report.

## Single-item Gemini 3.8 Flash check

The current model check uses `google/gemini-3.8-flash` through OpenRouter's
direct chat-completions endpoint. It sends exactly one existing run-5
applicability job (`becoming-angry-oewn` / `intensity`) and does not import its
answer. Preview its full prompt and response schema with:

```sh
python3 -B scripts/try-gemini-batch.py --direct
```

With `OPENROUTER_API_KEY` set, `--direct --execute` calls the model once;
subsequent runs reuse the saved response. The exact request, full API response,
and parsed output are in `.wordmap-work/model-eval/gemini-3.8-flash-batch-becoming-angry/`
as `direct-request.json`, `direct-response.json`, and `direct-output.json`.
The earlier discounted batch submission is a separate asynchronous request;
stopping its local poller does not cancel that server-side batch.

## Direct Gemini 3.8 Flash semantic jobs

New semantic jobs use `scripts/openrouter-direct-semantic-jobs.py` and the
normal OpenRouter chat-completions endpoint, with model
`google/gemini-3.8-flash`. Each job is one synchronous request; `--limit`
selects how many to process sequentially, not an API batch. Every request and
response is saved under `.wordmap-work/openrouter-direct/<run>/<stage>/`, so
rerunning the same job reuses its saved response. Schema, envelope and source
IDs are checked before an output file and exact per-job model provenance are
written. Only `--execute` permits billable calls.

Run 6 is a provenance-aware fork of run 5. It retained all 502 successful
Codex-runtime jobs, 26 review outcomes, and their dependent generated data,
then records new Gemini 3.8 Flash work per job. Run 5's semantic data remains
unchanged. Run 6's manifest names the mixed policy instead of incorrectly claiming every result
came from one model. The direct worker refuses run 5. The
stage loop for run 6 is:

```sh
cargo run -- map export 6 category --partition <lexname>
python3 -B scripts/openrouter-direct-semantic-jobs.py 6 category \
  --partition <lexname> --limit 1 --execute
cargo run -- map import 6 category --partition <lexname>
```

Repeat direct calls and imports until that stage is complete, then advance to
direction, independent novel-direction review, applicability, and ranking.

The seven `verb.body` category batches submitted before this switch remain
in flight; do not send direct duplicates for those 27 jobs. The old
`scripts/openrouter-semantic-batches.py` now accepts only `collect`, to retrieve
their results when ready:

```sh
python3 -B scripts/openrouter-semantic-batches.py collect 6 category --execute
cargo run -- map import 6 category --partition verb.body
```

Those batch IDs and statuses are saved under
`.wordmap-work/openrouter-batches/6/category/`. The first direct job was
`noun.phenomenon`/`oewn-11429173-n`; it validated and imported as
`not_comparable`, with $0.0059685 reported direct-call cost.
