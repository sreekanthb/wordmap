"""Offline tests for the read-only semantic-model comparison runner."""

import importlib.util
import json
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "compare_semantic_models", ROOT / "scripts" / "compare-semantic-models.py"
)
COMPARE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COMPARE)


class CompareSemanticModelsTest(unittest.TestCase):
    def test_existing_baseline_outputs_match_local_contract(self):
        jobs = COMPARE.collect_jobs(5, 2, 20260916)
        self.assertEqual({job[0] for job in jobs}, set(COMPARE.STAGES))
        for stage, payload, baseline in jobs:
            schema_path = ROOT / "data" / "curation" / "schemas" / f"{stage}-output.schema.json"
            schema = json.loads(schema_path.read_text())
            self.assertEqual(COMPARE.schema_errors(baseline, schema), [])
            COMPARE.WORKER.validate_envelope(payload, baseline)
            COMPARE.WORKER.validate_references(stage, payload, baseline)
            self.assertIsInstance(COMPARE.compare(stage, baseline, baseline), dict)

    def test_schema_rejects_missing_extra_and_wrong_typed_fields(self):
        schema = {"type": "object", "additionalProperties": False,
                  "required": ["valid"], "properties": {"valid": {"type": "boolean"}}}
        self.assertEqual(COMPARE.schema_errors({"valid": True}, schema), [])
        self.assertTrue(COMPARE.schema_errors({"valid": "yes"}, schema))
        self.assertTrue(COMPARE.schema_errors({"valid": True, "extra": 1}, schema))
        self.assertTrue(COMPARE.schema_errors({}, schema))

    def test_rank_comparison_handles_ties_and_reversals(self):
        baseline = {"orderedGroups": [["a", "b"], ["c"]]}
        same = {"orderedGroups": [["a", "b"], ["c"]]}
        reverse = {"orderedGroups": [["c"], ["a", "b"]]}
        self.assertEqual(COMPARE.compare("ranking", baseline, same)["pairwiseOrderAgreement"], 1)
        self.assertEqual(COMPARE.compare("ranking", baseline, reverse)["pairwiseOrderAgreement"], 1 / 3)


if __name__ == "__main__":
    unittest.main()
