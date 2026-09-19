#!/usr/bin/env python3
"""Run WordMap semantic jobs through direct Gemini 3.8 Flash calls.

Each job is one synchronous API request. Saved responses make retries
idempotent locally. Existing asynchronous batches are neither resubmitted nor
overwritten; select_jobs excludes their still-in-flight job IDs.
"""

import argparse
import hashlib
import importlib.util
import json
import sqlite3
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "wordmap_openrouter_batches", ROOT / "scripts" / "openrouter-semantic-batches.py"
)
BATCHES = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BATCHES)
DIRECT_URL = "https://openrouter.ai/api/v1/chat/completions"


def record_provenance(database, run_id, job_id):
    connection = sqlite3.connect(database)
    try:
        row = connection.execute(
            "SELECT prompt_version FROM generation_runs WHERE id = ?", (run_id,)
        ).fetchone()
        if row is None:
            raise ValueError(f"mapping run {run_id} does not exist")
        connection.execute(
            """INSERT INTO mapping_job_provenance
               (generation_run_id, job_id, model, provider, prompt_version)
               VALUES (?, ?, ?, 'openrouter-direct', ?)
               ON CONFLICT(generation_run_id, job_id) DO UPDATE SET
                 model = excluded.model, provider = excluded.provider,
                 source_run_id = NULL, source_job_id = NULL,
                 external_batch_id = NULL,
                 prompt_version = excluded.prompt_version,
                 recorded_at = CURRENT_TIMESTAMP""",
            (run_id, job_id, BATCHES.MODEL, row[0]),
        )
        connection.commit()
    finally:
        connection.close()


def process_job(args, job, schema):
    request = BATCHES.request_for(args, [job])["requests"][0]["body"]
    identity = json.dumps([job["jobId"], job["inputHash"], request], sort_keys=True)
    digest = hashlib.sha256(identity.encode()).hexdigest()[:20]
    folder = ROOT / ".wordmap-work/openrouter-direct" / str(args.run_id) / args.stage / digest
    folder.mkdir(parents=True, exist_ok=True)
    request_path = folder / "request.json"
    if request_path.exists() and json.loads(request_path.read_text()) != request:
        raise ValueError(f"saved request differs for {job['jobId']}")
    BATCHES.save_json(request_path, request)
    response_path = folder / "response.json"
    if response_path.exists():
        response = json.loads(response_path.read_text())
    elif args.execute:
        response = BATCHES.api_call("POST", DIRECT_URL, request)
        BATCHES.save_json(response_path, response)
    else:
        return {"jobId": job["jobId"], "status": "dry_run", "request": str(request_path)}
    choices = response.get("choices") or []
    if not choices or not isinstance(choices[0].get("message", {}).get("content"), str):
        raise ValueError(f"direct response for {job['jobId']} has no text content")
    answer = json.loads(choices[0]["message"]["content"])
    errors = BATCHES.SCHEMA_CHECK.schema_errors(answer, schema)
    if errors:
        raise ValueError(f"{job['jobId']} schema: {'; '.join(errors[:5])}")
    BATCHES.WORKER.validate_envelope(job, answer)
    BATCHES.WORKER.validate_references(args.stage, job, answer)
    output_path = BATCHES.work_dir(args.run_id, args.stage) / "output" / (
        BATCHES.safe_name(job["jobId"]) + ".json"
    )
    output_path.parent.mkdir(parents=True, exist_ok=True)
    BATCHES.save_json(output_path, answer)
    BATCHES.save_json(folder / "output.json", answer)
    record_provenance(args.database, args.run_id, job["jobId"])
    return {"jobId": job["jobId"], "status": "validated", "output": str(output_path),
            "usage": response.get("usage")}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run_id", type=int)
    parser.add_argument("stage", choices=BATCHES.STAGES)
    parser.add_argument("--partition", required=True)
    parser.add_argument("--limit", type=int, default=1)
    parser.add_argument("--database", type=Path, default=ROOT / "wordmap.sqlite3")
    parser.add_argument("--execute", action="store_true", help="allow billable direct requests")
    args = parser.parse_args()
    if args.limit < 1 or args.limit > 16:
        parser.error("limit must be between 1 and 16")
    args.batch_size = args.limit
    jobs = BATCHES.select_jobs(args)
    schema = json.loads(
        (ROOT / "data/curation/schemas" / f"{args.stage}-output.schema.json").read_text()
    )
    results = [process_job(args, job, schema) for job in jobs]
    print(json.dumps({"selected": len(jobs), "model": BATCHES.MODEL,
                      "transport": "direct", "results": results}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, ValueError, KeyError, sqlite3.Error,
            json.JSONDecodeError) as error:
        print(f"error: {error}", file=sys.stderr)
        raise SystemExit(1) from None
