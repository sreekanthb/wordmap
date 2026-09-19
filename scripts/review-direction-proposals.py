#!/usr/bin/env python3
"""Review pending WordMap directions in isolated Codex contexts and apply decisions via CLI."""

import argparse
import concurrent.futures
import json
import os
import sqlite3
import subprocess
import tempfile
from pathlib import Path


def safe_filename(value: str) -> str:
    return "".join(character if character.isalnum() or character in "-_." else "_" for character in value)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("run_id", type=int)
    parser.add_argument("--partition", required=True)
    parser.add_argument("--database", default=os.environ.get("WORDMAP_DB_PATH", "wordmap.sqlite3"))
    parser.add_argument("--concurrency", type=int, default=4)
    parser.add_argument("--batch-size", type=int, default=4)
    parser.add_argument("--limit", type=int, default=100)
    return parser.parse_args()


def full_direction_registry(connection: sqlite3.Connection, run_id: int) -> list[dict]:
    rows = connection.execute(
        """
        SELECT slug, name, kind, low_label, high_label, description, 0 AS generated
        FROM directions
        UNION ALL
        SELECT slug, name, kind, low_label, high_label, description, 1 AS generated
        FROM generated_directions generated_direction
        WHERE generation_run_id = ?
          AND NOT EXISTS (SELECT 1 FROM directions manual WHERE manual.slug = generated_direction.slug)
        ORDER BY slug
        """,
        (run_id,),
    ).fetchall()
    return [
        {
            "slug": row["slug"],
            "name": row["name"],
            "kind": row["kind"],
            "lowLabel": row["low_label"],
            "highLabel": row["high_label"],
            "description": row["description"],
        }
        for row in rows
    ]


def wrapped_schema(single_schema: Path, output_count: int) -> dict:
    item_schema = json.loads(single_schema.read_text())
    item_schema.pop("$schema", None)
    return {
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "additionalProperties": False,
        "required": ["outputs"],
        "properties": {
            "outputs": {
                "type": "array",
                "minItems": output_count,
                "maxItems": output_count,
                "items": item_schema,
            }
        },
    }


def review_batch(
    jobs: list[dict], schema: Path, output_dir: Path, codex: str, timeout: int
) -> list[dict]:
    payloads = []
    for job in jobs:
        review_id = f"direction-review:{job['category']['slug']}:{job['proposal']['slug']}"
        payloads.append(
            {
                "schemaVersion": 1,
                "runId": job["runId"],
                "reviewId": review_id,
                "task": "Approve or reject one novel semantic direction before it can affect generated rankings.",
                "category": job["category"],
                "representatives": job["representatives"],
                "proposal": job["proposal"],
            }
        )
    direction_registry = jobs[0]["directionRegistry"]
    prompt = f"""You are the independent review gate for WordMap semantic directions.
Review every item independently and return exactly one JSON object with an `outputs` array
matching the output schema. Do not use tools, browse, or read files. Copy schemaVersion, runId,
reviewId, categorySlug, and directionSlug exactly for each item.

Approve only if the proposed direction:
- is a meaningful comparison dimension for at least two supplied representative senses;
- has a defensible low-to-high or bipolar interpretation supported by definitions;
- is not merely topic, spelling, lexical specificity, popularity, medical severity, or moral worth;
- is not semantically duplicated by an existing registry direction under another slug;
- is ordered or bipolar. Reject typed/categorical proposals until WordMap has non-ordinal typed navigation.

Reject rather than inventing precision. The reason must be concise and evidence-based.

COMPLETE DIRECTION REGISTRY SHARED BY EVERY REVIEW:
{json.dumps(direction_registry, ensure_ascii=False, separators=(',', ':'))}

REVIEW INPUT JSON ARRAY:
{json.dumps(payloads, ensure_ascii=False, separators=(',', ':'))}
"""
    with tempfile.TemporaryDirectory(prefix="wordmap-direction-review-") as temporary:
        temporary_path = Path(temporary)
        schema_path = temporary_path / "schema.json"
        response_path = temporary_path / "response.json"
        schema_path.write_text(json.dumps(wrapped_schema(schema, len(jobs)), ensure_ascii=False))
        command = [
            codex,
            "exec",
            "--ephemeral",
            "--skip-git-repo-check",
            "--sandbox",
            "read-only",
            "--output-schema",
            str(schema_path),
            "--output-last-message",
            str(response_path),
            "-",
        ]
        completed = subprocess.run(
            command,
            input=prompt,
            text=True,
            capture_output=True,
            timeout=timeout,
            cwd="/private/tmp",
            check=False,
        )
        if completed.returncode != 0:
            detail = (completed.stderr or completed.stdout)[-4000:]
            raise RuntimeError(f"direction review batch failed: {detail}")
        response = json.loads(response_path.read_text())
    outputs = response.get("outputs", [])
    outputs_by_id = {output.get("reviewId"): output for output in outputs}
    expected_ids = {payload["reviewId"] for payload in payloads}
    if len(outputs) != len(outputs_by_id) or set(outputs_by_id) != expected_ids:
        raise ValueError("direction review output IDs do not exactly match the inputs")
    validated = []
    for job, payload in zip(jobs, payloads):
        review_id = payload["reviewId"]
        output = outputs_by_id[review_id]
        expected = {
            "schemaVersion": 1,
            "runId": job["runId"],
            "reviewId": review_id,
            "categorySlug": job["category"]["slug"],
            "directionSlug": job["proposal"]["slug"],
        }
        for field, value in expected.items():
            if output.get(field) != value:
                raise ValueError(f"{review_id}: output {field} does not match the input")
        output_path = output_dir / f"{safe_filename(review_id)}.json"
        output_path.write_text(json.dumps(output, indent=2, ensure_ascii=False) + "\n")
        validated.append(output)
    return validated


def main() -> None:
    args = parse_args()
    if args.concurrency < 1 or args.batch_size < 1 or args.limit < 1:
        raise SystemExit("--concurrency, --batch-size and --limit must be positive")
    repository = Path(__file__).resolve().parents[1]
    database = Path(args.database).resolve()
    binary = Path(os.environ.get("WORDMAP_BIN", repository / "target" / "debug" / "wordmap"))
    schema = repository / "data" / "curation" / "schemas" / "direction-review-output.schema.json"
    codex = os.environ.get("WORDMAP_CODEX_BIN", "codex")
    timeout = int(os.environ.get("WORDMAP_CODEX_TIMEOUT_SECONDS", "300"))

    connection = sqlite3.connect(database)
    connection.row_factory = sqlite3.Row
    run_exists = connection.execute(
        "SELECT 1 FROM generation_runs WHERE id = ?", (args.run_id,)
    ).fetchone()
    if run_exists is None:
        raise ValueError(f"unknown generation run {args.run_id}")
    direction_registry = full_direction_registry(connection, args.run_id)
    work_directory = Path(
        connection.execute(
            "SELECT work_directory FROM mapping_run_metadata WHERE generation_run_id = ?",
            (args.run_id,),
        ).fetchone()[0]
    ).resolve()
    rows = connection.execute(
        """
        SELECT DISTINCT proposal.category_slug, proposal.slug, proposal.name, proposal.kind,
               proposal.low_label, proposal.high_label, proposal.description,
               proposal.inherit_to_children, proposal.priority, proposal.confidence,
               category.name AS category_name, category.description AS category_description
        FROM mapping_direction_proposals proposal
        JOIN generated_categories category
          ON category.generation_run_id = proposal.generation_run_id
         AND category.slug = proposal.category_slug
        JOIN generated_category_candidates link
          ON link.generation_run_id = proposal.generation_run_id
         AND link.category_slug = proposal.category_slug
        JOIN mapping_candidates candidate
          ON candidate.generation_run_id = link.generation_run_id
         AND candidate.candidate_id = link.candidate_id
        WHERE proposal.generation_run_id = ? AND proposal.status = 'pending'
          AND candidate.partition_key = ?
        ORDER BY proposal.category_slug, proposal.slug
        LIMIT ?
        """,
        (args.run_id, args.partition, args.limit),
    ).fetchall()
    jobs = []
    for row in rows:
        input_path = work_directory / "direction" / "input" / f"{safe_filename('direction:' + row['category_slug'])}.json"
        direction_input = json.loads(input_path.read_text())
        jobs.append(
            {
                "runId": args.run_id,
                "category": {
                    "slug": row["category_slug"],
                    "name": row["category_name"],
                    "description": row["category_description"],
                },
                "representatives": direction_input["representatives"],
                "proposal": {
                    "slug": row["slug"],
                    "name": row["name"],
                    "kind": row["kind"],
                    "lowLabel": row["low_label"],
                    "highLabel": row["high_label"],
                    "description": row["description"],
                    "inheritToChildren": bool(row["inherit_to_children"]),
                    "priority": row["priority"],
                    "confidence": row["confidence"],
                },
                "directionRegistry": direction_registry,
            }
        )
    connection.close()

    output_dir = work_directory / "direction-review" / "output"
    output_dir.mkdir(parents=True, exist_ok=True)
    decisions = []
    batches = [jobs[index : index + args.batch_size] for index in range(0, len(jobs), args.batch_size)]
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.concurrency) as executor:
        futures = [
            executor.submit(review_batch, batch, schema, output_dir, codex, timeout)
            for batch in batches
        ]
        for future in concurrent.futures.as_completed(futures):
            decisions.extend(future.result())

    environment = os.environ.copy()
    environment["WORDMAP_DB_PATH"] = str(database)
    for output in sorted(decisions, key=lambda item: (item["categorySlug"], item["directionSlug"])):
        completed = subprocess.run(
            [
                str(binary),
                "map",
                "review-direction",
                str(args.run_id),
                output["categorySlug"],
                output["directionSlug"],
                output["decision"],
            ],
            text=True,
            capture_output=True,
            env=environment,
            check=False,
        )
        if completed.returncode != 0:
            raise RuntimeError(completed.stderr or completed.stdout)
    print(
        json.dumps(
            {
                "runId": args.run_id,
                "partitionKey": args.partition,
                "batchSize": args.batch_size,
                "invocations": len(batches),
                "reviewed": len(decisions),
                "approved": sum(item["decision"] == "approve" for item in decisions),
                "rejected": sum(item["decision"] == "reject" for item in decisions),
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    main()
