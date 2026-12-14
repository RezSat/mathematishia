import json
import unittest
from pathlib import Path

import mathematishia


class TypedOperationWireTests(unittest.TestCase):
    def test_shared_operation_fixtures(self):
        root = Path(__file__).resolve().parents[3] / "tests" / "problem_corpus"
        inputs = (root / "operation_v1.jsonl").read_text(encoding="utf-8").splitlines()
        expected = (root / "operation_v1_expected.jsonl").read_text(encoding="utf-8").splitlines()
        assert len(inputs) == len(expected)
        for i, (request, answer) in enumerate(zip(inputs, expected)):
            assert json.loads(mathematishia.operation_json(request)) == json.loads(answer), i
