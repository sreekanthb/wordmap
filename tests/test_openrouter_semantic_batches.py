"""Offline request/contract checks for the resumable OpenRouter transport."""

import argparse
import importlib.util
import json
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "openrouter_semantic_batches", ROOT / "scripts" / "openrouter-semantic-batches.py"
)
BATCHES = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BATCHES)


class OpenRouterSemanticBatchesTest(unittest.TestCase):
    def test_same_stage_requests_preserve_job_identity(self):
        source = next((ROOT / ".wordmap-work/5/applicability/input").glob("*.json"))
        job = json.loads(source.read_text())
        args = argparse.Namespace(stage="applicability")
        request = BATCHES.request_for(args, [job, job])
        self.assertEqual(request["model"], "google/gemini-3.8-flash")
        self.assertEqual(len(request["requests"]), 2)
        first, second = request["requests"]
        self.assertNotEqual(first["custom_id"], second["custom_id"])
        self.assertEqual(first["body"]["response_format"], second["body"]["response_format"])
        self.assertIn(job["inputHash"], first["body"]["messages"][0]["content"])

    def test_filename_matches_rust_mapping_worker(self):
        self.assertEqual(BATCHES.safe_name("category:abc.def/x"), "category_abc.def_x")

    def test_refuses_run_pinned_to_another_model(self):
        args = argparse.Namespace(
            database=ROOT / "wordmap.sqlite3", run_id=5, stage="category",
            partition="noun.feeling", batch_size=4,
        )
        with self.assertRaisesRegex(ValueError, "pinned to"):
            BATCHES.select_jobs(args)


if __name__ == "__main__":
    unittest.main()
