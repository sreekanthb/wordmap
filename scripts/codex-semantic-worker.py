#!/usr/bin/env python3
"""Run one WordMap semantic job in a fresh, ephemeral Codex context."""

import json
import hashlib
import os
import subprocess
import sys
import tempfile
from pathlib import Path


STAGE_GUIDANCE = {
    "category": """
Decide whether the candidate is a coherent user-facing semantic comparison category.
Prefer keep or not_comparable. Do not keep a group merely because its words are related.
A kept group must support at least one useful named direction. Use a stable lowercase slug,
normally suffixed with -oewn. For keep/merge, use one or more allowed source roots and fill
the category fields. For terminal decisions, use null category fields and empty arrays.
Use split only when the supplied roots clearly form multiple independently coherent scopes.
""",
    "direction": """
Choose zero to two useful semantic directions. Reuse an exact directionRegistry slug and
definition whenever it matches. Propose a new direction only when no registry item expresses
the same dimension. A direction must compare meanings, not spelling, topic popularity, moral
worth, or arbitrary specificity. Prefer one strong direction over several weak ones. If the
glosses do not support a defensible contrast, return not_comparable with no directions.
""",
    "applicability": """
Account for every supplied synset exactly once. Include it only when its definition can be
meaningfully compared and supplies enough evidence for relative placement on the named direction.
Exclude generic definitions that name the measured property but give no basis for locating the
sense along it, as well as peripheral or merely related meanings. Give a short definition-based
reason. Use needsReview only for genuine ambiguity. Do not rank.
""",
    "ranking": """
Order every applicable supplied synset from the direction's low pole to its high pole.
Use tied groups whenever the definitions do not justify a distinction. Preserve anchor
consistency. Exclude a synset with a definition-based reason rather than inventing precision.
If the supplied definitions support no useful contrast, return one tied group; the importer will
record that this direction is unusable for the category. Never manufacture two groups merely to
satisfy the direction.
Do not rank social value, medical severity, frequency, or importance unless that is explicitly
the direction and directly supported by the supplied definitions.
""",
}

WORKER_PROMPT_VERSION = "wordmap-batched-v2"
ENVELOPE_FIELDS = ("schemaVersion", "runId", "jobId", "inputHash")


def stage_for(payload: dict) -> str:
    stage = str(payload.get("jobId", "")).split(":", 1)[0]
    if stage not in STAGE_GUIDANCE:
        raise ValueError(f"unsupported job stage: {stage!r}")
    return stage


def validate_envelope(payload: dict, output: dict) -> None:
    for field in ("schemaVersion", "runId", "jobId", "inputHash"):
        if output.get(field) != payload.get(field):
            raise ValueError(f"output {field} does not exactly match the input")


def validate_references(stage: str, payload: dict, output: dict) -> None:
    if stage == "category":
        allowed = set(payload["allowedSourceRoots"])
        referenced = set(output["sourceRoots"])
        for split in output["splits"]:
            referenced.update(split["sourceRoots"])
        if not referenced <= allowed:
            raise ValueError("category output references a source root outside the input")
        return

    if stage == "direction":
        registry = {item["slug"] for item in payload["directionRegistry"]}
        if not set(output["rejectedRegistryDirections"]) <= registry:
            raise ValueError("direction output rejects an unknown registry direction")
        slugs = [item["slug"] for item in output["directions"]]
        if len(slugs) != len(set(slugs)):
            raise ValueError("direction output contains duplicate slugs")
        if len(slugs) > 2:
            raise ValueError("direction output contains more than two directions")
        return

    supplied = {item["id"] for item in payload["synsets"]}
    if stage == "applicability":
        included = output["included"]
        excluded = [item["synsetId"] for item in output["excluded"]]
        review = output["needsReview"]
        accounted = included + excluded + review
    else:
        if output["directionSlug"] != payload["direction"]["slug"]:
            raise ValueError("ranking output direction does not match the input")
        ranked = [item for group in output["orderedGroups"] for item in group]
        excluded = [item["synsetId"] for item in output["excluded"]]
        accounted = ranked + excluded
    if len(accounted) != len(set(accounted)):
        raise ValueError(f"{stage} output accounts for a synset more than once")
    if set(accounted) != supplied:
        raise ValueError(f"{stage} output does not account for every supplied synset")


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


def cache_key(stage: str, model: str, schema: Path, payload: dict) -> str:
    semantic_payload = {
        key: value for key, value in payload.items() if key not in ENVELOPE_FIELDS
    }
    material = {
        "workerPromptVersion": WORKER_PROMPT_VERSION,
        "stage": stage,
        "model": model,
        "schema": json.loads(schema.read_text()),
        "guidance": STAGE_GUIDANCE[stage].strip(),
        "payload": semantic_payload,
    }
    encoded = json.dumps(material, sort_keys=True, ensure_ascii=False, separators=(",", ":"))
    return hashlib.sha256(encoded.encode()).hexdigest()


def runtime_cache_identity() -> str:
    """Avoid reusing semantic output across independently selected Codex runtimes."""
    return f"codex-runtime-selected:{os.environ.get('CODEX_SESSION_ID', 'unknown-session')}"


def bind_cached_output(payload: dict, cached_body: dict) -> dict:
    output = dict(cached_body)
    for field in ENVELOPE_FIELDS:
        output[field] = payload[field]
    return output


def main() -> None:
    arguments = sys.argv[1:]
    if not arguments or len(arguments) % 2:
        raise SystemExit(
            "usage: codex-semantic-worker.py <input.json> <output.json> "
            "[<input.json> <output.json> ...]"
        )
    pairs = [
        (Path(arguments[index]).resolve(), Path(arguments[index + 1]).resolve())
        for index in range(0, len(arguments), 2)
    ]
    maximum_batch = int(os.environ.get("WORDMAP_CODEX_MAX_BATCH_SIZE", "8"))
    if len(pairs) > maximum_batch:
        raise ValueError(f"batch contains {len(pairs)} jobs; maximum is {maximum_batch}")
    payloads = [json.loads(input_path.read_text()) for input_path, _ in pairs]
    stages = {stage_for(payload) for payload in payloads}
    if len(stages) != 1:
        raise ValueError("one worker batch cannot mix semantic stages")
    stage = stages.pop()
    repository = Path(__file__).resolve().parents[1]
    single_schema = repository / "data" / "curation" / "schemas" / f"{stage}-output.schema.json"
    codex = os.environ.get("WORDMAP_CODEX_BIN", "codex")
    timeout = int(os.environ.get("WORDMAP_CODEX_TIMEOUT_SECONDS", "600"))
    cache_root = Path(
        os.environ.get("WORDMAP_SEMANTIC_CACHE_DIR", repository / ".wordmap-work" / "cache")
    ).resolve()
    cache_directory = cache_root / stage
    cache_directory.mkdir(parents=True, exist_ok=True)
    outputs_by_id = {}
    uncached_payloads = []
    cache_paths = {}
    for payload in payloads:
        path = cache_directory / f"{cache_key(stage, runtime_cache_identity(), single_schema, payload)}.json"
        cache_paths[payload["jobId"]] = path
        if path.is_file():
            try:
                output = bind_cached_output(payload, json.loads(path.read_text()))
                validate_envelope(payload, output)
                validate_references(stage, payload, output)
                outputs_by_id[payload["jobId"]] = output
                continue
            except (KeyError, TypeError, ValueError, json.JSONDecodeError):
                pass
        uncached_payloads.append(payload)
    prompt = f"""You are an offline semantic-data worker for WordMap. Process every input
independently and return exactly one JSON object with an `outputs` array matching the supplied
schema. Return one output for every input and preserve each input's schemaVersion, runId, jobId,
and inputHash exactly. Do not use tools, browse, read repository files, or discuss your reasoning.
Ground every judgment only in the corresponding input's source IDs, lemmas, definitions,
registry, and task. Prefer explicit exclusion or needs_review over guessing. Do not let one
input's subject matter influence another input's semantic decision.

{STAGE_GUIDANCE[stage].strip()}

INPUT JSON ARRAY:
{json.dumps(uncached_payloads, ensure_ascii=False, separators=(',', ':'))}
"""
    for _, output_path in pairs:
        output_path.parent.mkdir(parents=True, exist_ok=True)
        output_path.unlink(missing_ok=True)
    outputs = []
    if uncached_payloads:
        with tempfile.TemporaryDirectory(prefix="wordmap-semantic-batch-") as temporary:
            temporary_path = Path(temporary)
            schema_path = temporary_path / "schema.json"
            response_path = temporary_path / "response.json"
            schema_path.write_text(
                json.dumps(
                    wrapped_schema(single_schema, len(uncached_payloads)), ensure_ascii=False
                )
            )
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
                raise RuntimeError(f"codex exited with {completed.returncode}: {detail}")
            if not response_path.is_file():
                raise RuntimeError("codex did not write the requested batch output")
            response = json.loads(response_path.read_text())
        outputs = response.get("outputs", [])
    generated_by_id = {output.get("jobId"): output for output in outputs}
    expected_generated_ids = {payload["jobId"] for payload in uncached_payloads}
    if len(outputs) != len(generated_by_id) or set(generated_by_id) != expected_generated_ids:
        raise ValueError("batch output job IDs do not exactly match the uncached inputs")
    for payload in uncached_payloads:
        output = generated_by_id[payload["jobId"]]
        validate_envelope(payload, output)
        validate_references(stage, payload, output)
        outputs_by_id[payload["jobId"]] = output
        cached_body = {
            key: value for key, value in output.items() if key not in ENVELOPE_FIELDS
        }
        cache_path = cache_paths[payload["jobId"]]
        temporary_cache_path = cache_path.with_suffix(f".{os.getpid()}.tmp")
        temporary_cache_path.write_text(
            json.dumps(cached_body, indent=2, ensure_ascii=False) + "\n"
        )
        temporary_cache_path.replace(cache_path)
    for payload, (_, output_path) in zip(payloads, pairs):
        output = outputs_by_id[payload["jobId"]]
        validate_envelope(payload, output)
        validate_references(stage, payload, output)
        output_path.write_text(json.dumps(output, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
