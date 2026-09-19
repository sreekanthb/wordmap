#!/usr/bin/env python3
"""Read-only, bounded comparison of API models with existing WordMap job outputs.

Uses only Python's standard library. Nothing is imported into SQLite or run 5.
An explicit --execute is required before any billable request is made.
"""

import argparse
import hashlib
import importlib.util
import json
import os
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
STAGES = ("category", "direction", "applicability", "ranking")
API_URL = "https://openrouter.ai/api/v1/chat/completions"


def load_worker():
    spec = importlib.util.spec_from_file_location(
        "wordmap_codex_worker", ROOT / "scripts" / "codex-semantic-worker.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


WORKER = load_worker()


def schema_errors(value, schema, location="output"):
    """Validate the JSON Schema features used by the four checked-in contracts."""
    if "anyOf" in schema:
        if not any(not schema_errors(value, branch, location) for branch in schema["anyOf"]):
            return [f"{location}: no anyOf branch matches"]
        return []
    kind = schema.get("type")
    types = {
        "object": lambda v: isinstance(v, dict),
        "array": lambda v: isinstance(v, list),
        "string": lambda v: isinstance(v, str),
        "integer": lambda v: isinstance(v, int) and not isinstance(v, bool),
        "number": lambda v: isinstance(v, (int, float)) and not isinstance(v, bool),
        "boolean": lambda v: isinstance(v, bool),
        "null": lambda v: v is None,
    }
    if kind and not types[kind](value):
        return [f"{location}: expected {kind}"]
    if "enum" in schema and value not in schema["enum"]:
        return [f"{location}: value is outside enum"]
    errors = []
    if isinstance(value, dict):
        properties = schema.get("properties", {})
        errors.extend(f"{location}.{key}: missing" for key in schema.get("required", []) if key not in value)
        if schema.get("additionalProperties") is False:
            errors.extend(f"{location}.{key}: extra field" for key in value if key not in properties)
        for key in value.keys() & properties.keys():
            errors.extend(schema_errors(value[key], properties[key], f"{location}.{key}"))
    elif isinstance(value, list):
        if len(value) < schema.get("minItems", 0) or len(value) > schema.get("maxItems", float("inf")):
            errors.append(f"{location}: array length outside bounds")
        for index, item in enumerate(value):
            errors.extend(schema_errors(item, schema.get("items", {}), f"{location}[{index}]"))
    elif isinstance(value, (int, float)) and not isinstance(value, bool):
        if value < schema.get("minimum", float("-inf")) or value > schema.get("maximum", float("inf")):
            errors.append(f"{location}: number outside bounds")
    return errors


def job_key(payload):
    return hashlib.sha256(payload["jobId"].encode()).hexdigest()[:20]


def sample_bucket(payload):
    candidate = payload.get("candidate", {})
    if candidate.get("partOfSpeech"):
        return candidate["partOfSpeech"]
    synsets = payload.get("representatives") or payload.get("synsets") or []
    if synsets:
        return synsets[0]["id"].rsplit("-", 1)[-1]
    return "other"


def collect_jobs(run_id, per_stage, seed):
    jobs = []
    for stage in STAGES:
        base = ROOT / ".wordmap-work" / str(run_id) / stage
        candidates = []
        for input_path in sorted((base / "input").glob("*.json")):
            baseline_path = base / "output" / input_path.name
            if not baseline_path.is_file():
                continue
            payload = json.loads(input_path.read_text())
            baseline = json.loads(baseline_path.read_text())
            if baseline.get("inputHash") != payload.get("inputHash") or baseline.get("jobId") != payload.get("jobId"):
                continue
            sort_key = hashlib.sha256(f"{seed}:{payload['jobId']}".encode()).hexdigest()
            candidates.append((sort_key, stage, payload, baseline))
        candidates.sort()
        if not candidates:
            raise ValueError(f"no paired input/output jobs found for run {run_id} stage {stage}")
        buckets = {}
        for item in candidates:
            buckets.setdefault(sample_bucket(item[2]), []).append(item)
        selected = []
        while len(selected) < per_stage and any(buckets.values()):
            for bucket in sorted(buckets):
                if buckets[bucket] and len(selected) < per_stage:
                    selected.append(buckets[bucket].pop(0))
        jobs.extend((stage, payload, baseline) for _, stage, payload, baseline in selected)
    return jobs


def compare(stage, baseline, candidate):
    if stage == "category":
        return {
            "decisionMatch": baseline["decision"] == candidate["decision"],
            "baselineDecision": baseline["decision"],
            "candidateDecision": candidate["decision"],
            "sourceRootsMatch": set(baseline["sourceRoots"]) == set(candidate["sourceRoots"]),
        }
    if stage == "direction":
        old = {item["slug"] for item in baseline["directions"]}
        new = {item["slug"] for item in candidate["directions"]}
        return {
            "outcomeMatch": baseline["outcome"] == candidate["outcome"],
            "baselineDirections": sorted(old),
            "candidateDirections": sorted(new),
            "directionJaccard": len(old & new) / len(old | new) if old | new else 1.0,
        }
    if stage == "applicability":
        old, new = set(baseline["included"]), set(candidate["included"])
        return {
            "baselineIncluded": len(old),
            "candidateIncluded": len(new),
            "includedJaccard": len(old & new) / len(old | new) if old | new else 1.0,
            "changedSynsets": sorted(old ^ new),
        }
    old_rank = {synset: index for index, group in enumerate(baseline["orderedGroups"]) for synset in group}
    new_rank = {synset: index for index, group in enumerate(candidate["orderedGroups"]) for synset in group}
    shared = sorted(old_rank.keys() & new_rank.keys())
    equal, compared = 0, 0
    for left_index, left in enumerate(shared):
        for right in shared[left_index + 1 :]:
            old_sign = (old_rank[left] > old_rank[right]) - (old_rank[left] < old_rank[right])
            new_sign = (new_rank[left] > new_rank[right]) - (new_rank[left] < new_rank[right])
            equal += old_sign == new_sign
            compared += 1
    return {
        "baselineRanked": len(old_rank),
        "candidateRanked": len(new_rank),
        "sharedRanked": len(shared),
        "pairwiseOrderAgreement": equal / compared if compared else None,
        "comparedPairs": compared,
    }


def request_model(api_key, model, stage, payload, schema, timeout):
    prompt = (
        "You are an offline WordMap semantic-data worker. Return exactly one JSON object "
        "matching the supplied schema. Preserve schemaVersion, runId, jobId, and inputHash "
        "exactly. Ground judgments only in the supplied source IDs, lemmas, definitions, "
        "registry, and task. Prefer exclusion or needs_review over guessing.\n\n"
        + WORKER.STAGE_GUIDANCE[stage].strip()
        + "\n\nINPUT JSON:\n"
        + json.dumps(payload, ensure_ascii=False, separators=(",", ":"))
    )
    body = {
        "model": model,
        "messages": [{"role": "user", "content": prompt}],
        "response_format": {
            "type": "json_schema",
            "json_schema": {"name": f"wordmap_{stage}", "strict": True, "schema": schema},
        },
        "provider": {"require_parameters": True},
        "stream": False,
    }
    data = json.dumps(body, ensure_ascii=False).encode()
    for attempt in range(3):
        request = urllib.request.Request(
            API_URL,
            data=data,
            headers={"Authorization": f"Bearer {api_key}", "Content-Type": "application/json"},
            method="POST",
        )
        try:
            with urllib.request.urlopen(request, timeout=timeout) as response:
                result = json.load(response)
            message = result["choices"][0]["message"]
            if not isinstance(message.get("content"), str):
                raise ValueError("API returned no text content")
            return json.loads(message["content"]), result.get("usage", {}), result.get("model")
        except urllib.error.HTTPError as error:
            detail = error.read(800).decode("utf-8", errors="replace")
            if error.code not in (429, 500, 502, 503, 504) or attempt == 2:
                raise RuntimeError(f"HTTP {error.code}: {detail}") from None
            time.sleep(2**attempt)
    raise AssertionError("unreachable")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-id", type=int, default=5)
    parser.add_argument("--per-stage", type=int, default=3, help="default 3: at most 12 calls per model")
    parser.add_argument("--seed", type=int, default=20260916)
    parser.add_argument("--model", default="z-ai/glm-5.3-flash", help="one OpenRouter model ID")
    parser.add_argument("--output-dir", type=Path)
    parser.add_argument("--timeout", type=int, default=120)
    parser.add_argument("--execute", action="store_true", help="allow billable API requests")
    args = parser.parse_args()
    if args.per_stage < 1 or args.per_stage > 25:
        parser.error("--per-stage must be between 1 and 25")
    if args.run_id < 1:
        parser.error("--run-id must be positive")
    models = [args.model]
    if "/" not in args.model or ".." in args.model or args.model.startswith("/"):
        parser.error("--model must be a single provider/model ID")
    jobs = collect_jobs(args.run_id, args.per_stage, args.seed)
    output_dir = args.output_dir or ROOT / ".wordmap-work" / "model-eval" / f"run-{args.run_id}-seed-{args.seed}"
    print(f"Baseline run {args.run_id}; {len(jobs)} jobs; models: {', '.join(models)}")
    if not args.execute:
        for stage, payload, _ in jobs:
            print(f"  {stage}: {payload['jobId']}")
        print("Dry run: no API calls. Add --execute to run and write the comparison report.")
        return
    api_key = os.environ.get("OPENROUTER_API_KEY")
    if not api_key:
        parser.error("set OPENROUTER_API_KEY in the environment before --execute")
    output_dir.mkdir(parents=True, exist_ok=True)
    rows = []
    for model in models:
        model_dir = output_dir / model.replace("/", "__")
        model_dir.mkdir(parents=True, exist_ok=True)
        for stage, payload, baseline in jobs:
            result_path = model_dir / f"{stage}-{job_key(payload)}.json"
            if result_path.is_file():
                saved = json.loads(result_path.read_text())
                if saved.get("inputHash") != payload["inputHash"] or saved.get("model") != model:
                    raise ValueError(f"stale result at {result_path}; choose a new --output-dir")
                # Preserve API responses (including invalid semantic answers), but
                # retry jobs that never received a response, such as DNS failures.
                if "output" in saved:
                    rows.append(saved)
                    continue
            schema = json.loads((ROOT / "data" / "curation" / "schemas" / f"{stage}-output.schema.json").read_text())
            schema.pop("$schema", None)
            print(f"Calling {model}: {payload['jobId']}", flush=True)
            try:
                output, usage, served_model = request_model(api_key, model, stage, payload, schema, args.timeout)
                errors = schema_errors(output, schema)
                if not errors:
                    try:
                        WORKER.validate_envelope(payload, output)
                        WORKER.validate_references(stage, payload, output)
                    except (KeyError, TypeError, ValueError) as error:
                        errors.append(str(error))
                comparison = compare(stage, baseline, output) if not errors else None
                row = {"model": model, "servedModel": served_model, "stage": stage,
                       "jobId": payload["jobId"], "inputHash": payload["inputHash"],
                       "valid": not errors, "errors": errors, "comparison": comparison,
                       "usage": usage, "baseline": baseline, "output": output}
            except (RuntimeError, ValueError, KeyError, json.JSONDecodeError, urllib.error.URLError) as error:
                row = {"model": model, "stage": stage, "jobId": payload["jobId"],
                       "inputHash": payload["inputHash"], "valid": False,
                       "errors": [str(error)], "comparison": None}
            result_path.write_text(json.dumps(row, indent=2, ensure_ascii=False) + "\n")
            rows.append(row)
    summary = {"runId": args.run_id, "seed": args.seed, "perStage": args.per_stage, "models": {}}
    for model in models:
        model_rows = [row for row in rows if row["model"] == model]
        usage = {name: sum(row.get("usage", {}).get(name, 0) or 0 for row in model_rows)
                 for name in ("prompt_tokens", "completion_tokens", "cost")}
        stage_summary = {}
        for stage in STAGES:
            stage_rows = [row for row in model_rows if row["stage"] == stage]
            comparisons = [row["comparison"] for row in stage_rows if row["comparison"]]
            metric = {
                "category": "decisionMatch",
                "direction": "outcomeMatch",
                "applicability": "includedJaccard",
                "ranking": "pairwiseOrderAgreement",
            }[stage]
            values = [item[metric] for item in comparisons if item[metric] is not None]
            stage_summary[stage] = {
                "jobs": len(stage_rows), "valid": sum(row["valid"] for row in stage_rows),
                "metric": metric, "meanAgreement": sum(values) / len(values) if values else None,
                "scoredJobs": len(values),
            }
        summary["models"][model] = {
            "jobs": len(model_rows), "valid": sum(row["valid"] for row in model_rows),
            "byStage": stage_summary,
            "reportedUsage": usage,
        }
    (output_dir / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps(summary, indent=2))
    print(f"Per-job baseline/output/difference files: {output_dir}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        print(f"error: {error}", file=sys.stderr)
        raise SystemExit(1) from None
