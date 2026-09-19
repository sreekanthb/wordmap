#!/usr/bin/env python3
"""Collect earlier OpenRouter batches; new jobs use direct Gemini calls.

This transport never modifies SQLite. Export jobs first; import only after a
completed batch has produced validated output files. Each invocation handles
one same-stage batch and persists its request/response for audit and resume.
"""

import argparse
import hashlib
import importlib.util
import json
import os
import sqlite3
import sys
import urllib.error
import urllib.request
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MODEL = "google/gemini-3.8-flash"
MIXED_MODEL = "mixed:codex-runtime-selected+google/gemini-3.8-flash"
URL = "https://openrouter.ai/api/beta/batches"
STAGES = ("category", "direction", "applicability", "ranking")


def load_module(filename, name):
    spec = importlib.util.spec_from_file_location(name, ROOT / "scripts" / filename)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


WORKER = load_module("codex-semantic-worker.py", "wordmap_worker")
SCHEMA_CHECK = load_module("compare-semantic-models.py", "wordmap_schema_check")


def save_json(path, value):
    temporary = path.with_suffix(path.suffix + f".{os.getpid()}.tmp")
    temporary.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n")
    temporary.replace(path)


def api_call(method, url, payload=None):
    key = os.environ.get("OPENROUTER_API_KEY")
    if not key:
        raise ValueError("OPENROUTER_API_KEY is not set")
    data = json.dumps(payload, ensure_ascii=False).encode() if payload is not None else None
    request = urllib.request.Request(
        url, data=data, method=method,
        headers={"Authorization": f"Bearer {key}", "Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(request, timeout=90) as response:
            return json.load(response)
    except urllib.error.HTTPError as error:
        detail = error.read(1000).decode("utf-8", errors="replace")
        raise RuntimeError(f"OpenRouter HTTP {error.code}: {detail}") from None


def work_dir(run_id, stage):
    return ROOT / ".wordmap-work" / str(run_id) / stage


def safe_name(job_id):
    return "".join(
        character if character.isascii() and (character.isalnum() or character in "-_.") else "_"
        for character in job_id
    )


def select_jobs(args):
    connection = sqlite3.connect(args.database)
    try:
        run = connection.execute(
            "SELECT model FROM generation_runs WHERE id = ?", (args.run_id,)
        ).fetchone()
        if run is None:
            raise ValueError(f"mapping run {args.run_id} does not exist")
        if run[0] not in (MODEL, MIXED_MODEL):
            raise ValueError(
                f"mapping run {args.run_id} is pinned to {run[0]!r}, not Gemini or "
                "the provenance-aware mixed continuation"
            )
        rows = connection.execute(
            """SELECT job_id, input_hash FROM mapping_jobs
               WHERE generation_run_id = ? AND stage = ? AND partition_key = ?
                 AND status IN ('exported', 'failed')
               ORDER BY job_id""",
            (args.run_id, args.stage, args.partition),
        ).fetchall()
    finally:
        connection.close()
    held = set()
    base = ROOT / ".wordmap-work/openrouter-batches" / str(args.run_id) / args.stage
    for folder in base.glob("*"):
        state_path = folder / "state.json"
        jobs_path = folder / "jobs.json"
        if not state_path.is_file() or not jobs_path.is_file():
            continue
        state = json.loads(state_path.read_text())
        submitted = json.loads(jobs_path.read_text())
        if state.get("status") in ("validating", "in_progress", "finalizing"):
            held.update(job["jobId"] for job in submitted)
        elif state.get("status") == "completed":
            collection_path = folder / "collection.json"
            if collection_path.is_file():
                collection = json.loads(collection_path.read_text())
                held.update(collection.get("validJobIds", []))
            else:
                held.update(job["jobId"] for job in submitted)
    jobs = []
    for job_id, input_hash in rows:
        if job_id in held:
            continue
        source = work_dir(args.run_id, args.stage) / "input" / f"{safe_name(job_id)}.json"
        payload = json.loads(source.read_text())
        if payload["jobId"] != job_id or payload["inputHash"] != input_hash:
            raise ValueError(f"input file disagrees with database for {job_id}")
        jobs.append(payload)
        if len(jobs) == args.batch_size:
            break
    return jobs


def request_for(args, jobs):
    schema = json.loads((ROOT / "data/curation/schemas" / f"{args.stage}-output.schema.json").read_text())
    schema.pop("$schema", None)
    requests = []
    for index, payload in enumerate(jobs):
        prompt = (
            "You are an offline WordMap semantic-data worker. Return exactly one JSON object "
            "matching the supplied schema. Preserve schemaVersion, runId, jobId, and inputHash "
            "exactly. Ground judgments only in this input. Prefer needsReview over guessing.\n\n"
            + WORKER.STAGE_GUIDANCE[args.stage].strip()
            + "\n\nINPUT JSON:\n"
            + json.dumps(payload, ensure_ascii=False, separators=(",", ":"))
        )
        requests.append({
            "custom_id": f"job-{index:04d}",
            "body": {
                "model": MODEL,
                "messages": [{"role": "user", "content": prompt}],
                "response_format": {
                    "type": "json_schema",
                    "json_schema": {"name": f"wordmap_{args.stage}", "strict": True, "schema": schema},
                },
                "provider": {"require_parameters": True},
            },
        })
    return {"endpoint": "/v1/chat/completions", "model": MODEL, "requests": requests}


def batch_dir(args, jobs):
    identity = {
        "attempt": args.attempt,
        "jobs": [(job["jobId"], job["inputHash"]) for job in jobs],
    }
    digest = hashlib.sha256(json.dumps(identity).encode()).hexdigest()[:20]
    return ROOT / ".wordmap-work/openrouter-batches" / str(args.run_id) / args.stage / digest


def submit(args):
    jobs = select_jobs(args)
    if not jobs:
        print(json.dumps({"selected": 0, "message": "no unsent exported jobs in this partition"}))
        return
    payload = request_for(args, jobs)
    folder = batch_dir(args, jobs)
    folder.mkdir(parents=True, exist_ok=True)
    request_path = folder / "request.json"
    if request_path.exists() and json.loads(request_path.read_text()) != payload:
        raise ValueError("saved request differs from current jobs/schema")
    save_json(request_path, payload)
    save_json(folder / "jobs.json", jobs)
    state_path = folder / "state.json"
    if state_path.exists():
        batch = json.loads(state_path.read_text())
    elif args.execute:
        batch = api_call("POST", URL, payload)
        if not batch.get("id"):
            raise ValueError("batch submission returned no ID")
        save_json(state_path, batch)
    else:
        print(json.dumps({"selected": len(jobs), "stage": args.stage, "request": str(request_path),
                          "message": "dry run; add --execute to submit"}))
        return
    print(json.dumps({"selected": len(jobs), "batchId": batch["id"],
                      "status": batch["status"], "state": str(state_path)}))


def collect(args):
    base = ROOT / ".wordmap-work/openrouter-batches" / str(args.run_id) / args.stage
    folders = [base / args.batch_key] if args.batch_key else sorted(base.glob("*"))
    reports = []
    schema = json.loads((ROOT / "data/curation/schemas" / f"{args.stage}-output.schema.json").read_text())
    for folder in folders:
        state_path = folder / "state.json"
        if not state_path.exists():
            continue
        state = json.loads(state_path.read_text())
        if state["status"] != "completed":
            if not args.execute:
                reports.append({"batchId": state["id"], "status": state["status"]})
                continue
            state = api_call("GET", f"{URL}/{state['id']}")
            save_json(state_path, state)
        report = {"batchId": state["id"], "status": state["status"],
                  "valid": 0, "validJobIds": [], "invalid": []}
        if state["status"] == "completed":
            jobs = json.loads((folder / "jobs.json").read_text())
            results = {item["custom_id"]: item for item in state.get("results") or []}
            for index, job in enumerate(jobs):
                item = results.get(f"job-{index:04d}", {})
                response = item.get("response") or {}
                body = response.get("body") or {}
                choices = body.get("choices") or []
                try:
                    if item.get("error") or response.get("status_code") != 200 or not choices:
                        raise ValueError(f"API result failed: {item.get('error') or response.get('status_code')}")
                    answer = json.loads(choices[0]["message"]["content"])
                    errors = SCHEMA_CHECK.schema_errors(answer, schema)
                    if errors:
                        raise ValueError("; ".join(errors[:5]))
                    WORKER.validate_envelope(job, answer)
                    WORKER.validate_references(args.stage, job, answer)
                    output_path = work_dir(args.run_id, args.stage) / "output" / f"{safe_name(job['jobId'])}.json"
                    output_path.parent.mkdir(parents=True, exist_ok=True)
                    save_json(output_path, answer)
                    connection = sqlite3.connect(args.database)
                    try:
                        prompt_version = connection.execute(
                            "SELECT prompt_version FROM generation_runs WHERE id = ?",
                            (args.run_id,),
                        ).fetchone()[0]
                        connection.execute(
                            """INSERT INTO mapping_job_provenance
                               (generation_run_id, job_id, model, provider,
                                external_batch_id, prompt_version)
                               VALUES (?, ?, ?, 'openrouter-batch', ?, ?)
                               ON CONFLICT(generation_run_id, job_id) DO UPDATE SET
                                 model = excluded.model, provider = excluded.provider,
                                 source_run_id = NULL, source_job_id = NULL,
                                 external_batch_id = excluded.external_batch_id,
                                 prompt_version = excluded.prompt_version,
                                 recorded_at = CURRENT_TIMESTAMP""",
                            (args.run_id, job["jobId"], MODEL, state["id"], prompt_version),
                        )
                        connection.commit()
                    finally:
                        connection.close()
                    report["valid"] += 1
                    report["validJobIds"].append(job["jobId"])
                except (KeyError, TypeError, ValueError, json.JSONDecodeError) as error:
                    report["invalid"].append({"jobId": job["jobId"], "error": str(error)})
            save_json(folder / "collection.json", report)
        reports.append(report)
    print(json.dumps(reports, ensure_ascii=False, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("collect",))
    parser.add_argument("run_id", type=int)
    parser.add_argument("stage", choices=STAGES)
    parser.add_argument("--partition", help="required for submission")
    parser.add_argument("--batch-size", type=int, default=4)
    parser.add_argument("--attempt", type=int, default=1,
                        help="increment only to retry a failed/invalid batch after importing valid jobs")
    parser.add_argument("--database", type=Path, default=ROOT / "wordmap.sqlite3")
    parser.add_argument("--batch-key", help="one saved batch directory name to collect")
    parser.add_argument("--execute", action="store_true", help="allow billable submit or network poll")
    args = parser.parse_args()
    if args.batch_size < 1 or args.batch_size > 16:
        parser.error("batch size must be between 1 and 16")
    if args.attempt < 1:
        parser.error("attempt must be positive")
    collect(args)


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, ValueError, sqlite3.Error) as error:
        print(f"error: {error}", file=sys.stderr)
        raise SystemExit(1) from None
