#!/usr/bin/env python3
"""Fork a staged mapping run, preserving finished jobs and their provenance."""

import argparse
import json
import sqlite3
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MODEL = "mixed:codex-runtime-selected+google/gemini-3.8-flash"
TABLES = (
    "mapping_candidates", "mapping_synset_accounting", "mapping_jobs",
    "generated_categories", "generated_category_roots",
    "generated_category_candidates", "generated_category_edges",
    "generated_category_base_parents", "generated_directions",
    "mapping_direction_proposals", "generated_category_directions",
    "mapping_direction_participants", "mapping_rank_constraints",
    "mapping_rank_ties", "generated_rankings", "generated_ranking_members",
    "generated_semantic_relations",
)


def clone_table(connection, table, source_id, target_id):
    columns = [row[1] for row in connection.execute(f"PRAGMA table_info({table})")]
    if not columns or "generation_run_id" not in columns:
        raise ValueError(f"unexpected table schema: {table}")
    expressions = ["?" if column == "generation_run_id" else column for column in columns]
    if table == "mapping_jobs":
        expressions[columns.index("input_json")] = "json_set(input_json, '$.runId', ?)"
        expressions[columns.index("output_json")] = (
            "CASE WHEN output_json IS NULL THEN NULL "
            "ELSE json_set(output_json, '$.runId', ?) END"
        )
    sql = (f"INSERT INTO {table} ({', '.join(columns)}) "
           f"SELECT {', '.join(expressions)} FROM {table} WHERE generation_run_id = ?")
    parameters = [target_id]
    if table == "mapping_jobs":
        parameters.extend([target_id, target_id])
    parameters.append(source_id)
    connection.execute(sql, parameters)
    return connection.execute("SELECT changes()").fetchone()[0]


def fork(connection, source_id, work_root):
    source = connection.execute(
        """SELECT run.kind, run.model, run.prompt_version, metadata.source_version,
                  metadata.source_checksum, metadata.algorithm_version,
                  metadata.code_revision
           FROM generation_runs run
           JOIN mapping_run_metadata metadata ON metadata.generation_run_id = run.id
           WHERE run.id = ? AND run.status = 'generating'""", (source_id,),
    ).fetchone()
    if not source or source[1] != "codex-runtime-selected":
        raise ValueError("source must be the unfinished Codex-runtime mapping run")
    unfinished = connection.execute(
        "SELECT COUNT(*) FROM mapping_jobs WHERE generation_run_id = ? "
        "AND status NOT IN ('succeeded', 'needs_review')", (source_id,),
    ).fetchone()[0]
    if unfinished:
        raise ValueError(f"source has {unfinished} unfinished jobs; resolve them before forking")
    metadata = json.dumps({"schemaVersion": 1, "forkedFromRunId": source_id,
                           "modelPolicy": "per-job provenance; new jobs use Gemini 3.8 Flash"})
    cursor = connection.execute(
        """INSERT INTO generation_runs
           (kind, model, prompt_version, started_at, status, metadata_json)
           VALUES (?, ?, ?, CURRENT_TIMESTAMP, 'generating', ?)""",
        (source[0], MODEL, source[2], metadata),
    )
    target_id = cursor.lastrowid
    work_directory = (work_root / str(target_id)).resolve()
    connection.execute(
        """INSERT INTO mapping_run_metadata
           (generation_run_id, source_version, source_checksum, algorithm_version,
            code_revision, work_directory)
           VALUES (?, ?, ?, ?, ?, ?)""",
        (target_id, source[3], source[4], source[5], source[6], str(work_directory)),
    )
    counts = {table: clone_table(connection, table, source_id, target_id) for table in TABLES}
    connection.execute(
        """INSERT INTO mapping_job_provenance
           (generation_run_id, job_id, model, provider, source_run_id, source_job_id,
            external_batch_id, prompt_version)
           SELECT ?, job_id, model, provider, ?, job_id, external_batch_id,
                  prompt_version
           FROM mapping_job_provenance WHERE generation_run_id = ?""",
        (target_id, source_id, source_id),
    )
    inherited = connection.execute(
        "SELECT COUNT(*) FROM mapping_job_provenance WHERE generation_run_id = ?", (target_id,)
    ).fetchone()[0]
    expected = connection.execute(
        "SELECT COUNT(*) FROM mapping_jobs WHERE generation_run_id = ? "
        "AND status IN ('succeeded', 'needs_review')", (source_id,),
    ).fetchone()[0]
    if inherited != expected:
        raise ValueError(f"provenance mismatch: {inherited} inherited for {expected} terminal jobs")
    return target_id, work_directory, counts, inherited, source


def write_work_files(connection, run_id, source_run_id, work_directory, source):
    manifest = {
        "schemaVersion": 1, "runId": run_id,
        "sourceVersion": source[3], "sourceChecksum": source[4],
        "algorithmVersion": source[5], "promptVersion": source[2],
        "model": MODEL, "codeRevision": source[6],
        "workDirectory": str(work_directory), "status": "generating",
        "forkedFromRunId": source_run_id,
    }
    work_directory.mkdir(parents=True, exist_ok=False)
    (work_directory / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    for stage in ("category", "direction", "applicability", "ranking"):
        for kind in ("input", "output"):
            (work_directory / stage / kind).mkdir(parents=True)
    (work_directory / "profiles").mkdir()
    (work_directory / "reports").mkdir()
    for job_id, stage, input_json, output_json in connection.execute(
        "SELECT job_id, stage, input_json, output_json FROM mapping_jobs WHERE generation_run_id = ?",
        (run_id,),
    ):
        name = "".join(c if c.isascii() and (c.isalnum() or c in "-_.") else "_" for c in job_id)
        (work_directory / stage / "input" / f"{name}.json").write_text(input_json + "\n")
        if output_json:
            (work_directory / stage / "output" / f"{name}.json").write_text(output_json + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source_run_id", type=int)
    parser.add_argument("--database", type=Path, default=ROOT / "wordmap.sqlite3")
    parser.add_argument("--work-root", type=Path, default=ROOT / ".wordmap-work")
    args = parser.parse_args()
    connection = sqlite3.connect(args.database)
    connection.execute("PRAGMA foreign_keys = ON")
    try:
        connection.execute("BEGIN IMMEDIATE")
        run_id, directory, counts, inherited, source = fork(
            connection, args.source_run_id, args.work_root
        )
        if directory.exists():
            raise ValueError(f"target work directory already exists: {directory}")
        write_work_files(connection, run_id, args.source_run_id, directory, source)
        connection.commit()
    except BaseException:
        connection.rollback()
        raise
    finally:
        connection.close()
    print(json.dumps({"runId": run_id, "forkedFromRunId": args.source_run_id,
                      "model": MODEL, "inheritedJobs": inherited, "copiedRows": counts,
                      "workDirectory": str(directory)}, indent=2))


if __name__ == "__main__":
    main()
