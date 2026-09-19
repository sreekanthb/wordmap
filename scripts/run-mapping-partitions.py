#!/usr/bin/env python3
"""Resume one or more WordMap partitions through every isolated semantic stage."""

import argparse
import json
import os
import sqlite3
import subprocess
from pathlib import Path


STAGES = ("category", "direction", "applicability", "ranking")


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("run_id", type=int)
    parser.add_argument("--partition", action="append")
    parser.add_argument("--max-partitions", type=int)
    parser.add_argument("--database", default=os.environ.get("WORDMAP_DB_PATH", "wordmap.sqlite3"))
    parser.add_argument("--concurrency", type=int, default=4)
    parser.add_argument("--batch-size", type=int, default=4)
    parser.add_argument("--worker-limit", type=int, default=1000)
    parser.add_argument("--max-worker-attempts", type=int, default=3)
    return parser.parse_args()


class Runner:
    def __init__(self, args: argparse.Namespace) -> None:
        self.args = args
        self.repository = Path(__file__).resolve().parents[1]
        self.database = Path(args.database).resolve()
        self.binary = Path(os.environ.get("WORDMAP_BIN", self.repository / "target" / "debug" / "wordmap"))
        self.worker = self.repository / "scripts" / "codex-semantic-worker.py"
        self.reviewer = self.repository / "scripts" / "review-direction-proposals.py"
        self.environment = os.environ.copy()
        self.environment["WORDMAP_DB_PATH"] = str(self.database)

    def connection(self) -> sqlite3.Connection:
        connection = sqlite3.connect(self.database)
        connection.row_factory = sqlite3.Row
        return connection

    def run_json(self, command: list[str], escalated_worker: bool = False) -> dict:
        completed = subprocess.run(
            command,
            cwd=self.repository,
            env=self.environment,
            text=True,
            capture_output=True,
            check=False,
        )
        if completed.returncode != 0:
            detail = (completed.stderr or completed.stdout)[-8000:]
            raise RuntimeError(f"command failed ({completed.returncode}): {' '.join(command)}\n{detail}")
        try:
            result = json.loads(completed.stdout)
        except json.JSONDecodeError as error:
            raise RuntimeError(f"command did not return JSON: {' '.join(command)}\n{completed.stdout}") from error
        label = "worker" if escalated_worker else command[-1]
        print(json.dumps({"step": label, "result": result}, ensure_ascii=False), flush=True)
        return result

    def partitions(self) -> list[str]:
        if self.args.partition:
            return self.args.partition[: self.args.max_partitions]
        connection = self.connection()
        rows = connection.execute(
            """
            SELECT partition_key, COUNT(*) AS candidates, SUM(member_count) AS synsets
            FROM mapping_candidates
            WHERE generation_run_id = ? AND status = 'candidate'
            GROUP BY partition_key
            ORDER BY candidates, synsets, partition_key
            """,
            (self.args.run_id,),
        ).fetchall()
        connection.close()
        partitions = [row["partition_key"] for row in rows]
        return partitions[: self.args.max_partitions]

    def queued_jobs(self, stage: str, partition: str) -> int:
        connection = self.connection()
        count = connection.execute(
            """
            SELECT COUNT(*) FROM mapping_jobs
            WHERE generation_run_id = ? AND stage = ? AND partition_key = ?
              AND status IN ('exported', 'failed')
            """,
            (self.args.run_id, stage, partition),
        ).fetchone()[0]
        connection.close()
        return count

    def quarantined_jobs(self, stage: str, partition: str) -> int:
        connection = self.connection()
        count = connection.execute(
            """
            SELECT COUNT(*) FROM mapping_jobs
            WHERE generation_run_id = ? AND stage = ? AND partition_key = ?
              AND status = 'quarantined'
            """,
            (self.args.run_id, stage, partition),
        ).fetchone()[0]
        connection.close()
        return count

    def process_stage(self, stage: str, partition: str) -> None:
        self.run_json(
            [
                str(self.binary),
                "map",
                "export",
                str(self.args.run_id),
                stage,
                "--partition",
                partition,
            ]
        )
        imported = None
        for attempt in range(1, self.args.max_worker_attempts + 1):
            queued = self.queued_jobs(stage, partition)
            if queued == 0:
                break
            result = self.run_json(
                [
                    str(self.binary),
                    "map",
                    "worker",
                    str(self.args.run_id),
                    stage,
                    "--partition",
                    partition,
                    "--command",
                    str(self.worker),
                    "--limit",
                    str(min(queued, self.args.worker_limit)),
                    "--concurrency",
                    str(self.args.concurrency),
                    "--batch-size",
                    str(self.args.batch_size),
                ],
                escalated_worker=True,
            )
            imported = self.import_stage(stage, partition)
            if result["failed"] and attempt == self.args.max_worker_attempts:
                remaining = self.queued_jobs(stage, partition)
                raise RuntimeError(f"{remaining} {stage} workers still fail in {partition}")
        if imported is None:
            self.import_stage(stage, partition)

    def import_stage(self, stage: str, partition: str) -> dict:
        imported = self.run_json(
            [
                str(self.binary),
                "map",
                "import",
                str(self.args.run_id),
                stage,
                "--partition",
                partition,
            ]
        )
        if imported["quarantined"] or self.quarantined_jobs(stage, partition):
            raise RuntimeError(f"{stage} produced quarantined output in {partition}")
        return imported

    def review_directions(self, partition: str) -> None:
        self.run_json(
            [
                str(self.reviewer),
                str(self.args.run_id),
                "--partition",
                partition,
                "--database",
                str(self.database),
                "--concurrency",
                str(self.args.concurrency),
                "--batch-size",
                str(self.args.batch_size),
                "--limit",
                str(self.args.worker_limit),
            ],
            escalated_worker=True,
        )
        connection = self.connection()
        pending = connection.execute(
            """
            SELECT COUNT(*)
            FROM mapping_direction_proposals proposal
            JOIN generated_category_candidates link
              ON link.generation_run_id = proposal.generation_run_id
             AND link.category_slug = proposal.category_slug
            JOIN mapping_candidates candidate
              ON candidate.generation_run_id = link.generation_run_id
             AND candidate.candidate_id = link.candidate_id
            WHERE proposal.generation_run_id = ? AND proposal.status = 'pending'
              AND candidate.partition_key = ?
            """,
            (self.args.run_id, partition),
        ).fetchone()[0]
        connection.close()
        if pending:
            raise RuntimeError(f"{pending} direction proposals remain pending in {partition}")

    def verify_partition(self, partition: str) -> dict:
        connection = self.connection()
        statuses = {
            row["status"]: row["count"]
            for row in connection.execute(
                """
                SELECT status, COUNT(*) AS count FROM mapping_candidates
                WHERE generation_run_id = ? AND partition_key = ?
                GROUP BY status ORDER BY status
                """,
                (self.args.run_id, partition),
            )
        }
        unfinished = connection.execute(
            """
            SELECT COUNT(*) FROM mapping_jobs
            WHERE generation_run_id = ? AND partition_key = ?
              AND status NOT IN ('succeeded', 'needs_review')
            """,
            (self.args.run_id, partition),
        ).fetchone()[0]
        connection.close()
        if statuses.get("candidate", 0) or unfinished:
            raise RuntimeError(
                f"partition {partition} is incomplete: statuses={statuses}, unfinishedJobs={unfinished}"
            )
        return {"partitionKey": partition, "candidateStatuses": statuses, "unfinishedJobs": unfinished}

    def process_partition(self, partition: str) -> dict:
        print(json.dumps({"partitionStart": partition}), flush=True)
        self.process_stage("category", partition)
        self.process_stage("direction", partition)
        self.review_directions(partition)
        self.process_stage("applicability", partition)
        self.process_stage("ranking", partition)
        result = self.verify_partition(partition)
        print(json.dumps({"partitionComplete": result}), flush=True)
        return result


def main() -> None:
    args = parse_args()
    if (
        args.concurrency < 1
        or args.batch_size < 1
        or args.worker_limit < 1
        or args.max_worker_attempts < 1
    ):
        raise SystemExit("worker limits, batch size, and concurrency must be positive")
    runner = Runner(args)
    results = [runner.process_partition(partition) for partition in runner.partitions()]
    print(json.dumps({"runId": args.run_id, "completedPartitions": results}, indent=2))


if __name__ == "__main__":
    main()
