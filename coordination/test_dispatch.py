import json
import subprocess
import tempfile
import unittest
from pathlib import Path

from dispatch import (Blocked, CI_JOBS, Job, allowed_path, journal_write,
                      overlaps, parse_issue, select, valid_ci, verify_paths, host_lock, fingerprint)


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
        self.assertIsNone(parse_issue(value))

    def test_reject_invalid_scope(self):
        for path in [".github/workflows/ci.yml", "crates/kernel/src/lib.rs",
                     "crates/kernel/Cargo.toml", "crates/kernel/src/",
                     "crates/kernel/src/../lib.rs", "tests//a.rs",
                     "tests/../../secret.txt", "C:\\secret.txt", "tests/a:b.rs", "tests/a\nname.rs"]:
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

    def test_real_git_scope_guard(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            def run(*args):
                subprocess.run(("git", "-C", str(root), *args), check=True,
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            run("init")
            run("config", "user.name", "Scope Test")
            run("config", "user.email", "scope@example.invalid")
            run("config", "core.autocrlf", "false")
            src = root / "crates/kernel/src/limits.rs"
            test = root / "crates/kernel/tests/limits.rs"
            src.parent.mkdir(parents=True)
            test.parent.mkdir(parents=True)
            src.write_text("// old\n", encoding="utf-8")
            test.write_text("// old\n", encoding="utf-8")
            run("add", ".")
            run("commit", "-m", "Initial scope fixture")
            job = parse_issue(issue(paths=["crates/kernel/src/limits.rs",
                                          "crates/kernel/tests/limits.rs"]))
            src.write_text("// new\n", encoding="utf-8")
            with self.assertRaises(Blocked):
                verify_paths(root, job)
            test.write_text("// independent regression\n", encoding="utf-8")
            self.assertEqual(set(verify_paths(root, job)), set(job.paths))
            shared = root / "crates/kernel/src/lib.rs"
            shared.write_text("// unauthorized\n", encoding="utf-8")
            with self.assertRaises(Blocked):
                verify_paths(root, job)
            # No commit or reset occurred on refusal; preserve the file.
            self.assertTrue(shared.exists())

    def test_claim_fingerprint_and_case_insensitive_ownership(self):
        old = parse_issue(issue())
        revised = parse_issue(issue(priority=81))
        self.assertNotEqual(fingerprint(old), fingerprint(revised))
        self.assertTrue(overlaps(("tests/QA/",), ("tests/qa/cases.tsv",)))
        self.assertFalse(allowed_path("crates/kernel/src/LIB.rs"))

    def test_host_lock_refuses_second_dispatcher(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "lock"
            with host_lock(path):
                with self.assertRaises(Blocked):
                    with host_lock(path):
                        self.fail("second dispatcher acquired host lock")
            with host_lock(path):
                pass


if __name__ == "__main__":
    unittest.main()
