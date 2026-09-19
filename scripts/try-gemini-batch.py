#!/usr/bin/env python3
"""Submit or resume one read-only WordMap job on Gemini 3.8 Flash Batch.

The request and raw batch response are saved under .wordmap-work/model-eval/.
Only OPENROUTER_API_KEY is read; no response is imported into SQLite.
"""

import argparse
import importlib.util
import json
import os
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MODEL = "google/gemini-3.8-flash"
JOB_FILE = ROOT / ".wordmap-work/5/applicability/input/applicability_becoming-angry-oewn_intensity_0000.json"
BASELINE_FILE = ROOT / ".wordmap-work/5/applicability/output/applicability_becoming-angry-oewn_intensity_0000.json"
BATCH_URL = "https://openrouter.ai/api/beta/batches"
DIRECT_URL = "https://openrouter.ai/api/v1/chat/completions"


def load_worker():
    spec = importlib.util.spec_from_file_location(
        "wordmap_codex_worker", ROOT / "scripts" / "codex-semantic-worker.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def send(method, url, api_key, payload=None):
    body = json.dumps(payload, ensure_ascii=False).encode() if payload is not None else None
    request = urllib.request.Request(
        url, data=body, method=method,
        headers={"Authorization": f"Bearer {api_key}", "Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(request, timeout=90) as response:
            return json.load(response)
    except urllib.error.HTTPError as error:
        detail = error.read(1000).decode("utf-8", errors="replace")
        raise RuntimeError(f"OpenRouter HTTP {error.code}: {detail}") from None


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n")


def extract_content(batch):
    for item in batch.get("results") or []:
        response = item.get("response") or {}
        body = response.get("body") or response
        choices = body.get("choices") or []
        if choices:
            content = (choices[0].get("message") or {}).get("content")
            if isinstance(content, str):
                try:
                    return json.loads(content), body.get("usage"), None
                except json.JSONDecodeError as error:
                    return None, body.get("usage"), f"non-JSON model response: {error}"
        if item.get("error") or response.get("error"):
            return None, None, item.get("error") or response.get("error")
    return None, None, "no chat completion found in batch results"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--execute", action="store_true", help="make the selected billable model call")
    parser.add_argument("--direct", action="store_true", help="call the same job synchronously, without batch")
    parser.add_argument("--model", default=MODEL, help="OpenRouter model ID; default Gemini 3.8 Flash")
    parser.add_argument("--reasoning", action="store_true", help="enable model reasoning for a separate trial")
    parser.add_argument("--wait-seconds", type=int, default=600)
    args = parser.parse_args()
    if args.wait_seconds < 0:
        parser.error("--wait-seconds must be nonnegative")
    if "/" not in args.model or ".." in args.model or args.model.startswith("/"):
        parser.error("--model must be one provider/model ID")
    folder = ("gemini-3.8-flash-batch-becoming-angry" if args.model == MODEL else
              f"{args.model.replace('/', '__')}-becoming-angry")
    if args.reasoning:
        folder += "-reasoning"
    output_dir = ROOT / ".wordmap-work/model-eval" / folder
    payload = json.loads(JOB_FILE.read_text())
    baseline = json.loads(BASELINE_FILE.read_text())
    worker = load_worker()
    schema = json.loads((ROOT / "data/curation/schemas/applicability-output.schema.json").read_text())
    schema.pop("$schema", None)
    prompt = (
        "You are an offline WordMap semantic-data worker. Return exactly one JSON object "
        "matching the supplied schema. Preserve schemaVersion, runId, jobId, and inputHash "
        "exactly. Account for every supplied synset once. Ground judgments only in the "
        "supplied definitions and named direction. Prefer needsReview over guessing.\n\n"
        + worker.STAGE_GUIDANCE["applicability"].strip()
        + "\n\nINPUT JSON:\n"
        + json.dumps(payload, ensure_ascii=False, separators=(",", ":"))
    )
    request_body = {
        "endpoint": "/v1/chat/completions",
        "model": args.model,
        "requests": [{
            "custom_id": "wordmap-becoming-angry-intensity",
            "body": {
                "model": args.model,
                "messages": [{"role": "user", "content": prompt}],
                "response_format": {
                    "type": "json_schema",
                    "json_schema": {"name": "wordmap_applicability", "strict": True, "schema": schema},
                },
                "provider": {"require_parameters": True},
            },
        }],
    }
    if args.reasoning:
        request_body["requests"][0]["body"]["reasoning"] = {"enabled": True}
    print(f"Source input: {JOB_FILE}")
    print(f"Stored baseline: {BASELINE_FILE}")
    if not args.execute:
        print(json.dumps(request_body["requests"][0]["body"] if args.direct else request_body,
                         indent=2, ensure_ascii=False))
        print("Dry run: add --execute to call the model.")
        return
    api_key = os.environ.get("OPENROUTER_API_KEY")
    if not api_key:
        parser.error("OPENROUTER_API_KEY is not set")
    output_dir.mkdir(parents=True, exist_ok=True)
    if args.direct:
        direct_request = request_body["requests"][0]["body"]
        direct_request_path = output_dir / "direct-request.json"
        direct_response_path = output_dir / "direct-response.json"
        if direct_request_path.is_file() and json.loads(direct_request_path.read_text()) != direct_request:
            raise ValueError("saved direct request differs from the current job/schema")
        write_json(direct_request_path, direct_request)
        if direct_response_path.is_file():
            response = json.loads(direct_response_path.read_text())
        else:
            response = send("POST", DIRECT_URL, api_key, direct_request)
            write_json(direct_response_path, response)
        content = (response.get("choices") or [{}])[0].get("message", {}).get("content")
        if not isinstance(content, str):
            raise RuntimeError("direct response did not contain text content")
        try:
            output = json.loads(content)
        except json.JSONDecodeError:
            (output_dir / "direct-output.txt").write_text(content)
            raise RuntimeError("direct response was not JSON; raw content saved to direct-output.txt")
        write_json(output_dir / "direct-output.json", output)
        try:
            worker.validate_envelope(payload, output)
            worker.validate_references("applicability", payload, output)
            contract = "envelope and synset accounting passed"
        except (KeyError, TypeError, ValueError) as validation_error:
            contract = str(validation_error)
        print(f"Direct output: {output_dir / 'direct-output.json'}; {contract}")
        print(f"Usage: {response.get('usage')}")
        print(f"Matches stored included IDs: {set(output.get('included', [])) == set(baseline['included'])}")
        return
    request_path = output_dir / "request.json"
    batch_path = output_dir / "batch.json"
    if request_path.is_file() and json.loads(request_path.read_text()) != request_body:
        raise ValueError("saved request differs from current job/schema; use a new output directory")
    write_json(request_path, request_body)
    if batch_path.is_file():
        batch = json.loads(batch_path.read_text())
    else:
        batch = send("POST", BATCH_URL, api_key, request_body)
        if not batch.get("id"):
            raise RuntimeError(f"batch submission returned no id: {batch}")
        write_json(batch_path, batch)
        print(f"Submitted batch {batch['id']}", flush=True)
    batch_id = batch["id"]
    terminal = {"completed", "failed", "cancelled", "expired"}
    deadline = time.monotonic() + args.wait_seconds
    missing_lookups = 0
    while batch.get("status") not in terminal:
        try:
            batch = send("GET", f"{BATCH_URL}/{batch_id}", api_key)
            missing_lookups = 0
        except RuntimeError as error:
            if "HTTP 404:" not in str(error) or missing_lookups >= 5:
                raise
            missing_lookups += 1
            print(f"Batch status not visible yet ({missing_lookups}/6); retrying", flush=True)
            time.sleep(10)
            continue
        write_json(batch_path, batch)
        print(f"Batch {batch_id}: {batch.get('status')}", flush=True)
        if batch.get("status") in terminal or time.monotonic() >= deadline:
            break
        time.sleep(min(15, max(0, deadline - time.monotonic())))
    if batch.get("status") == "completed":
        write_json(output_dir / "batch-response.json", batch)
        output, usage, error = extract_content(batch)
        if output is not None:
            write_json(output_dir / "output.json", output)
            try:
                worker.validate_envelope(payload, output)
                worker.validate_references("applicability", payload, output)
                contract = "envelope and synset accounting passed"
            except (KeyError, TypeError, ValueError) as validation_error:
                contract = str(validation_error)
            print(f"Output: {output_dir / 'output.json'}; {contract}; usage={usage}")
            print(f"Matches stored included IDs: {set(output.get('included', [])) == set(baseline['included'])}")
        else:
            print(f"No parseable output: {error}; inspect {output_dir / 'batch-response.json'}")
    else:
        print(f"Current status: {batch.get('status')}; resume later with the same command")
    print(f"Saved request and batch state: {output_dir}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError) as error:
        print(f"error: {error}", file=sys.stderr)
        raise SystemExit(1) from None
