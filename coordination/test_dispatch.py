import json
import tempfile
import unittest
from pathlib import Path

from dispatch import (Blocked, CI_JOBS, Job, allowed_path, journal_write,
                      overlaps, parse_issue, select, valid_ci)


def issue(number=10, **overrides):
    meta = {"kind": "breadth", "priority": 80,
            "paths": ["crates/kernel/src/limits.rs"], "depends_on": []}
    meta.update(overrides)
    return {"number": number, "state": "open", "title": "Extend limits",
            "user": {"login": "RezSat"},
            "body": "<!-- continuous-queue\n" + json.dumps(meta) + "\n-->"}


class DispatchTests(unittest.TestCase):
    def test_only_owner_marked_open_issues(self):
        self.assertEqual(parse_issue(issue()).number, 10)
        value = issue()
        value["user"]["login"] = "outsider"
        self.assertIsNone(parse_issue(value))
        value = issue()
        value["state"] = "closed"
        self.assertIsNone(parse_issue(value))
        value = issue()
        value["pull_request"] = {}
        # The actual GitHub pull_request object is nonempty.
        value["pull_request"]["url"] = "https://api.github.com/example"
        self.assertIsNone(parse_issue(value))

    def test_reject_invalid_scope(self):
        for path in [".github/workflows/ci.yml", "crates/kernel/src/lib.rs",
                     "crates/kernel/Cargo.toml", "crates/kernel/src/",
                     "crates/kernel/src/../lib.rs", "tests//a.rs",
                     "tests/../../secret.txt", "C:\\secret.txt"]:
            with self.subTest(path=path):
                self.assertFalse(allowed_path(path))
                with self.assertRaises(Blocked):
                    parse_issue(issue(paths=[path]))
        with self.assertRaises(Blocked):
            parse_issue(issue(depends_on=[10]))

    def test_overlap_and_boundaries(self):
        self.assertTrue(overlaps(("tests/problem_corpus/",), ("tests/problem_corpus/a.tsv",)))
        self.assertTrue(overlaps(("tests/problem_corpus/",), ("tests/problem_corpus/",)))
        self.assertFalse(overlaps(("tests/problem_corpus/",), ("tests/problem_corpus2/a.tsv",)))
        self.assertTrue(overlaps(("crates/kernel/src/limits.rs",), ("crates/kernel/src/limits.rs",)))

    def test_selection_respects_kind_dependencies_and_reservation(self):
        jobs = [
            parse_issue(issue(11, priority=90)),
            parse_issue(issue(12, priority=85)),
            parse_issue(issue(13, kind="refinement", paths=["tests/independent_qa/a.tsv"], depends_on=[20])),
            parse_issue(issue(14, paths=["crates/kernel/src/trigonometry.rs"])),
        ]
        self.assertEqual([j.number for j in select(jobs, [], {20}, {"breadth": 2, "refinement": 1})],
                         [11, 13, 14])
        self.assertEqual([j.number for j in select(jobs, [jobs[0].paths], set(), {"breadth": 2, "refinement": 1})],
                         [14])
        self.assertEqual(select(jobs, [], {20}, {"breadth": 0, "refinement": 0}), [])

    def test_exact_ci(self):
        run = {"head_sha": "a", "head_branch": "main", "event": "push",
               "conclusion": "success", "path": ".github/workflows/ci.yml"}
        jobs = [{"name": name, "conclusion": "success"} for name in CI_JOBS]
        self.assertTrue(valid_ci(run, jobs, "a"))
        self.assertFalse(valid_ci(run, jobs, "b"))
        self.assertFalse(valid_ci(run, jobs[:-1], "a"))
        self.assertFalse(valid_ci(run, jobs + [jobs[0]], "a"))
        jobs[0]["conclusion"] = "skipped"
        self.assertFalse(valid_ci(run, jobs, "a"))

    def test_atomic_journal_replacement(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "state.json"
            journal_write(path, {"stage": "claimed"})
            journal_write(path, {"stage": "working"})
            self.assertEqual(json.loads(path.read_text()), {"stage": "working"})
            self.assertFalse(path.with_suffix(".tmp").exists())


if __name__ == "__main__":
    unittest.main()
