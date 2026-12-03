"""Bounded, single-host dispatch of approved engineering issues."""
from __future__ import annotations

import argparse
import concurrent.futures
import contextlib
import dataclasses
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import sys
import threading
import time

REPO = "RezSat/mathematishia"
REMOTE = "https://github.com/" + REPO + ".git"
PREFIX = "work/continuous-issue-"
MARKER = re.compile(r"<!-- continuous-queue\s+(\{[^\n]*\})\s*-->")
CI_JOBS = frozenset({
    "checks (ubuntu-latest)", "checks (windows-latest)",
    "wheel (ubuntu-latest, Python 3.10)",
    "wheel (ubuntu-latest, Python 3.12)",
    "wheel (windows-latest, Python 3.12)",
    "wheel (macos-latest, Python 3.12)",
    "source distribution rebuild (Python 3.12)",
})
SHARED = frozenset({
    "crates/kernel/src/lib.rs", "crates/mathema/src/lib.rs",
    "crates/frontend/src/lib.rs", "crates/frontend/src/problem.rs",
    "crates/frontend/src/school.rs", "crates/kernel/src/problem_result.rs",
    "crates/cli/src/lib.rs", "crates/python/src/lib.rs",
    "crates/python/python/mathematishia/__init__.py",
})
CHECKS = (
    ("cargo", "fmt", "--all", "--", "--check"),
    ("cargo", "check", "--workspace", "--all-targets", "--all-features", "--locked"),
    ("cargo", "clippy", "--workspace", "--all-targets", "--all-features", "--locked", "--", "-D", "warnings"),
    ("cargo", "test", "--workspace", "--all-features", "--locked"),
)
STYLE = (
    "Use professional, natural-language commit messages without Conventional Commit prefixes such as "
    "feat:, fix:, docs: or chore:. Prefer concise imperative descriptions of the actual engineering "
    "change. Write idiomatic Rust with minimal necessary comments, clean abstractions, meaningful names "
    "and no boilerplate or self-referential AI language. Make focused, reviewable commits, run formatting "
    "and tests before committing, and avoid unnecessary fixup commits. Preserve mathematical correctness, "
    "independent verification and explicit domain restrictions. Do not sacrifice clarity or safety merely "
    "to make the code look human-written."
)


class Blocked(RuntimeError):
    """A condition requiring coordinator attention, not destructive recovery."""


@dataclasses.dataclass(frozen=True)
class Job:
    number: int
    title: str
    body: str
    kind: str
    priority: int
    paths: tuple[str, ...]
    depends_on: tuple[int, ...]

    @property
    def branch(self):
        return PREFIX + str(self.number)


def owns(prefix, path):
    prefix, path = prefix.casefold(), path.casefold()
    return path.startswith(prefix) if prefix.endswith("/") else path == prefix


def overlaps(left, right):
    return any(owns(a, b.rstrip("/")) or owns(b, a.rstrip("/")) or a == b
               for a in left for b in right)


def allowed_path(path):
    if (not isinstance(path, str) or not path or "\\" in path or ":" in path
            or any(ord(char) < 32 for char in path)):
        return False
    name = path.rstrip("/")
    parts = PurePosixPath(name).parts
    if (not parts or any(p in (".", "..") or p.startswith(".") for p in name.split("/"))
            or name != "/".join(parts) or parts[0] not in {"crates", "tests"}):
        return False
    if any(owns(path, shared) for shared in SHARED):
        return False
    if name.casefold().endswith(("cargo.toml", "cargo.lock", "pyproject.toml", "build.rs")):
        return False
    # Broad whole-crate ownership would also cover manifests and shared adapters.
    if path.endswith("/") and not (
        re.fullmatch(r"crates/[^/]+/(src|tests)/[^/]+(?:/[^/]+)*/", path)
        or re.fullmatch(r"tests/[^/]+(?:/[^/]+)*/", path)
    ):
        return False
    return path.endswith("/") or PurePosixPath(name).suffix in {".rs", ".py", ".md", ".tsv", ".json", ".txt"}


def parse_issue(issue):
    if issue.get("state") != "open" or "pull_request" in issue or issue.get("user", {}).get("login") != "RezSat":
        return None
    body = issue.get("body") or ""
    matches = MARKER.findall(body)
    if not matches:
        return None
    if len(matches) != 1 or len(body) > 24000:
        raise Blocked("Ambiguous or oversized queue issue")
    meta = json.loads(matches[0])
    if set(meta) != {"kind", "priority", "paths", "depends_on"}:
        raise Blocked("Unexpected queue fields")
    paths = meta["paths"]
    deps = meta["depends_on"]
    number = issue["number"]
    if (meta["kind"] not in {"breadth", "refinement"}
            or type(meta["priority"]) is not int or not 0 <= meta["priority"] <= 100
            or not isinstance(paths, list) or not 1 <= len(paths) <= 32
            or not all(allowed_path(p) for p in paths)
            or not isinstance(deps, list) or len(deps) > 32
            or not all(type(n) is int and n > 0 and n != number for n in deps)):
        raise Blocked("Invalid scope or dependencies on issue #" + str(number))
    return Job(number, issue["title"], body, meta["kind"], meta["priority"],
               tuple(paths), tuple(deps))


def fingerprint(job):
    return hashlib.sha256((job.title + "\n" + job.body).encode("utf-8")).hexdigest()


def select(jobs, reservations, completed, capacity, excluded=()):
    """Select nonoverlapping work with deterministic priority and category limits."""
    selected = []
    reserved = list(reservations)
    remaining = dict(capacity)
    for job in sorted(jobs, key=lambda x: (-x.priority, x.number)):
        if (job.number in excluded or remaining.get(job.kind, 0) <= 0
                or not set(job.depends_on).issubset(completed)
                or any(overlaps(job.paths, paths) for paths in reserved)):
            continue
        selected.append(job)
        remaining[job.kind] -= 1
        reserved.append(job.paths)
    return selected


def valid_ci(run, jobs, sha):
    return (
        run.get("head_sha") == sha and run.get("head_branch") == "main"
        and run.get("event") == "push" and run.get("conclusion") == "success"
        and run.get("path", "").split("@")[0] == ".github/workflows/ci.yml"
        and len(jobs) == len(CI_JOBS)
        and {job["name"] for job in jobs} == CI_JOBS
        and all(job.get("conclusion") == "success" for job in jobs)
    )


def command(args, cwd, *, timeout=120, stdin=None, log=None, worker=False):
    env = os.environ.copy()
    env.update(GH_PROMPT_DISABLED="1", GIT_TERMINAL_PROMPT="0")
    if worker:
        for key in ("GH_TOKEN", "GITHUB_TOKEN", "GH_ENTERPRISE_TOKEN"):
            env.pop(key, None)
        env["CARGO_BUILD_JOBS"] = "2"
    options = dict(cwd=cwd, env=env, text=True, encoding="utf-8",
                   errors="replace", input=stdin, stderr=subprocess.STDOUT,
                   timeout=timeout, check=False)
    if log:
        # Long model/build streams go to disk, not twelve unbounded RAM buffers.
        with log.open("a", encoding="utf-8") as out:
            out.write("\n$ " + " ".join(args) + "\n")
            out.flush()
            result = subprocess.run(list(args), stdout=out, **options)
        output = ""
    else:
        result = subprocess.run(list(args), stdout=subprocess.PIPE, **options)
        output = result.stdout.strip()
    if result.returncode:
        raise Blocked(f"{args[0]} {args[1] if len(args)>1 else ''} exited {result.returncode}; inspect local logs")
    return output


def git(root, *args, **kwargs):
    return command(("git", "-C", str(root), *args), root, **kwargs)


def api(root, path, *, pages=False, method="GET", fields=()):
    args = ["gh", "api", "--method", method]
    if pages:
        args += ["--paginate", "--slurp"]
    args.append(path)
    for key, value in fields:
        args += ["-f", f"{key}={value}"]
    return json.loads(command(args, root))


def array_pages(root, path):
    return [item for page in api(root, path, pages=True) for item in page]


def sha_main(root):
    branch = api(root, f"repos/{REPO}/branches/main")
    if not branch.get("protected"):
        raise Blocked("main is not protected")
    sha = branch["commit"]["sha"]
    runs = api(root, f"repos/{REPO}/actions/runs?head_sha={sha}&branch=main&event=push&per_page=100")["workflow_runs"]
    for run in runs:
        if run.get("conclusion") != "success" or run.get("path", "").split("@")[0] != ".github/workflows/ci.yml":
            continue
        pages = api(root, f"repos/{REPO}/actions/runs/{run['id']}/jobs?filter=latest&per_page=100", pages=True)
        jobs = [job for page in pages for job in page["jobs"]]
        if valid_ci(run, jobs, sha):
            return sha, run["html_url"]
    raise Blocked("No exact-main seven-job CI success")


def remote_refs(root):
    return {name.removeprefix("refs/heads/"): sha for sha, name in
            (line.split("\t", 1) for line in git(root, "ls-remote", "--heads", "origin").splitlines())}


def journal_write(path, data):
    temp = path.with_suffix(".tmp")
    temp.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    os.replace(temp, path)


@contextlib.contextmanager
def host_lock(path):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a+b") as file:
        file.seek(0)
        if not file.read(1):
            file.write(b"0")
            file.flush()
        file.seek(0)
        try:
            if os.name == "nt":
                import msvcrt
                msvcrt.locking(file.fileno(), msvcrt.LK_NBLCK, 1)
            else:
                import fcntl
                fcntl.flock(file.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError as error:
            raise Blocked("Another dispatcher owns this checkout") from error
        try:
            yield
        finally:
            if os.name == "nt":
                file.seek(0)
                msvcrt.locking(file.fileno(), msvcrt.LK_UNLCK, 1)
            else:
                fcntl.flock(file.fileno(), fcntl.LOCK_UN)


def comment(root, issue, body):
    api(root, f"repos/{REPO}/issues/{issue}/comments", method="POST", fields=(("body", body),))


def issue_prs(root, job):
    return array_pages(root, f"repos/{REPO}/pulls?state=all&head=RezSat:{job.branch.replace('/', '%2F')}&per_page=100")


def workspace_state(workspace, base, branch):
    if git(workspace, "rev-parse", "HEAD") != base:
        raise Blocked("Worker changed commit history")
    if git(workspace, "branch", "--show-current") != branch:
        raise Blocked("Worker changed branch")
    if git(workspace, "remote", "get-url", "origin") != REMOTE:
        raise Blocked("Worker changed remote")


def verify_paths(workspace, job):
    git(workspace, "add", "-A")
    changed = git(workspace, "diff", "--cached", "--no-renames", "--name-only", "-z").split("\x00")
    changed = [p for p in changed if p]
    if not changed:
        raise Blocked("No implementation changes")
    if any(not allowed_path(p) or not any(owns(scope, p) for scope in job.paths) for p in changed):
        raise Blocked("Changes outside the approved issue paths")
    if not any("/tests/" in p or p.startswith("tests/") or p.endswith("_test.rs") for p in changed):
        # In-module tests may be valid; do not silently accept an untested patch.
        raise Blocked("No separate regression test changes; coordinator review required")
    for path in changed:
        entries = git(workspace, "ls-files", "--stage", "--", path).splitlines()
        if any(not entry.startswith("100644 ") for entry in entries):
            raise Blocked("Only ordinary nonexecutable files may be changed")
    git(workspace, "diff", "--cached", "--check")
    return changed


def process_job(root, workroot, job, base, ci, timeout, test_slots, resume=False):
    folder = workroot / str(job.number)
    folder.mkdir(parents=True, exist_ok=True)
    journal = folder / "state.json"
    workspace = folder / "checkout"
    log = folder / "worker.log"
    data = {"issue": job.number, "branch": job.branch, "base": base,
            "paths": list(job.paths), "kind": job.kind, "fingerprint": fingerprint(job), "stage": "planned"}
    try:
        if resume:
            data = json.loads(journal.read_text(encoding="utf-8"))
            if (data["paths"] != list(job.paths) or data["kind"] != job.kind
                    or data["branch"] != job.branch or data.get("fingerprint") != fingerprint(job)):
                raise Blocked("Journal scope no longer matches issue")
            base = data["base"]
        else:
            if journal.exists() or workspace.exists():
                raise Blocked("Existing local state; do not overwrite")
            journal_write(journal, data)
            # GitHub create-ref is atomic: an existing branch is never reset.
            api(root, f"repos/{REPO}/git/refs", method="POST",
                fields=(("ref", "refs/heads/" + job.branch), ("sha", base)))
            data["stage"] = "claimed"
            journal_write(journal, data)
            comment(root, job.number, f"Dispatcher claim: {job.branch} at {base}; verified CI {ci}. "
                    "Paths reserved until verified integration. No worker self-merge.")

        if data["stage"] in {"committed", "pushed"}:
            head = data["head"]
            if git(workspace, "rev-parse", "HEAD") != head or git(workspace, "status", "--porcelain"):
                raise Blocked("Committed workspace differs from journal")
            remote = remote_refs(root).get(job.branch)
            if remote == base and data["stage"] == "committed":
                git(workspace, "push", "origin", f"{head}:refs/heads/{job.branch}", timeout=180)
            elif remote != head:
                raise Blocked("Remote head changed after commit")
        else:
            if data["stage"] != "claimed":
                raise Blocked("Journal requires explicit recovery")
            if remote_refs(root).get(job.branch) != base:
                raise Blocked("Reserved remote head changed")
            if not workspace.exists():
                command(("git", "clone", "--single-branch", "--branch", job.branch,
                         "--no-hardlinks", REMOTE, str(workspace)), root, timeout=300, log=log)
            workspace_state(workspace, base, job.branch)
            if git(workspace, "status", "--porcelain"):
                raise Blocked("Claimed checkout unexpectedly dirty")
            data["stage"] = "working"
            journal_write(journal, data)
            rules = git(root, "show", f"{base}:coordination/ENGINEERING_RULES.md")
            prompt = (f"Implement only issue #{job.number} in the assigned isolated checkout.\n"
                      f"Verified base {base}. Allowed paths: {', '.join(job.paths)}.\n"
                      "Read relevant source and existing tests. Keep the diff bounded. "
                      "Continue any preserved local work only if it matches this scope. "
                      "Do not commit, push, merge, change branch, alter CI, access credentials, "
                      "install services or change other files. Write independent regression tests. "
                      "Report the actual scope, verification and limitations.\n\n"
                      + rules + "\n\nApproved issue:\n" + job.body + "\n\n" + STYLE)
            command(("codex", "-a", "never", "exec", "--sandbox", "workspace-write",
                     "--json", "-"), workspace, timeout=timeout, stdin=prompt, log=log, worker=True)
            workspace_state(workspace, base, job.branch)
            changed = verify_paths(workspace, job)
            tested_tree = git(workspace, "write-tree")
            with test_slots:
                for check in CHECKS:
                    command(check, workspace, timeout=timeout, log=log, worker=True)
            workspace_state(workspace, base, job.branch)
            if verify_paths(workspace, job) != changed or git(workspace, "write-tree") != tested_tree:
                raise Blocked("Staged content changed during verification")
            if remote_refs(root).get(job.branch) != base:
                raise Blocked("Remote head changed during work")
            if parse_issue(api(root, f"repos/{REPO}/issues/{job.number}")) != job:
                raise Blocked("Approved assignment changed during work")
            title = job.title.removeprefix("Continuous: ").strip()
            if not title or "\n" in title or len(title) > 120:
                raise Blocked("Invalid commit title")
            git(workspace, "commit", "-m", title, log=log)
            head = git(workspace, "rev-parse", "HEAD")
            if (git(workspace, "rev-parse", "HEAD^{tree}") != tested_tree
                    or git(workspace, "rev-parse", "HEAD^") != base
                    or git(workspace, "status", "--porcelain")):
                raise Blocked("Committed content differs from checked tree")
            data.update(stage="committed", head=head, changed=changed)
            journal_write(journal, data)
            git(workspace, "push", "origin", f"{head}:refs/heads/{job.branch}", timeout=180, log=log)
        data["stage"] = "pushed"
        journal_write(journal, data)
        if remote_refs(root).get(job.branch) != head:
            raise Blocked("Pushed head could not be verified")
        existing = issue_prs(root, job)
        if existing:
            if len(existing) != 1 or existing[0]["state"] != "open" or existing[0]["head"]["sha"] != head:
                raise Blocked("Unexpected existing PR")
            pr = existing[0]
        else:
            body = (f"Assignment #{job.number}; base {base}; exact head {head}.\n\n"
                    "Local fmt, workspace check, strict Clippy and workspace tests exited successfully. "
                    "Hosted CI and independent mathematical review remain required.\n\n"
                    "Changed paths:\n" + "\n".join("- " + p for p in data["changed"])
                    + "\n\nReview the actual diff, mathematical certificate and limitations before integration. "
                    "Do not close the issue until verified main.")
            pr = json.loads(command(("gh", "api", "--method", "POST", f"repos/{REPO}/pulls",
                                      "-f", "title=" + job.title, "-f", "head=" + job.branch,
                                      "-f", "base=main", "-f", "body=" + body, "-F", "draft=true"), root))
        data.update(stage="handed_off", pr=pr["number"])
        journal_write(journal, data)
        comment(root, job.number, f"Draft PR #{pr['number']} handed off at {head}. "
                "Local checks passed; coordinator must independently review and verify CI.")
        return f"#{job.number}: draft PR #{pr['number']} at {head}"
    except (Blocked, OSError, ValueError, KeyError, subprocess.TimeoutExpired) as error:
        # Never discard a dirty clone or reset a remote claim.
        data.update(stage="blocked", blocker=type(error).__name__)
        journal_write(journal, data)
        with log.open("a", encoding="utf-8") as out:
            out.write(f"\nBLOCKED: {error}\n")
        return f"#{job.number}: blocked; inspect {log}"


def snapshot(root, workroot):
    base, ci = sha_main(root)
    git(root, "fetch", "--prune", "origin", "+refs/heads/*:refs/remotes/origin/*", timeout=300)
    if git(root, "rev-parse", "refs/remotes/origin/main") != base:
        raise Blocked("main moved during snapshot")
    # Do not run a superseded dispatcher or policy after a coordinator update.
    if git(root, "diff", "--name-only", "HEAD", base, "--", "coordination", "AGENTS.md"):
        raise Blocked("Dispatcher policy changed; fast-forward and restart the host")
    issues = array_pages(root, f"repos/{REPO}/issues?state=open&per_page=100")
    jobs = [job for issue in issues if (job := parse_issue(issue))]
    by_branch = {job.branch: job for job in jobs}
    refs = remote_refs(root)
    if refs.get("main") != base:
        raise Blocked("main moved during snapshot")
    reservations, resumes, excluded = [], [], set()
    prs = array_pages(root, f"repos/{REPO}/pulls?state=open&per_page=100")
    pr_branches = {pr["head"]["ref"] for pr in prs if pr["head"]["repo"] and pr["head"]["repo"]["full_name"] == REPO}
    if any(not pr["head"]["repo"] or pr["head"]["repo"]["full_name"] != REPO
           or pr["head"]["ref"] not in by_branch for pr in prs):
        raise Blocked("External/manual PR active; coordinate before dispatch")
    for name, head in refs.items():
        if name == "main":
            continue
        if name not in by_branch:
            test = subprocess.run(("git", "-C", str(root), "merge-base", "--is-ancestor", head, base),
                                  stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            if test.returncode != 0:
                raise Blocked(f"Unrecognized unmerged branch {name}")
            continue
        job = by_branch[name]
        excluded.add(job.number)
        if any(overlaps(job.paths, previous) for previous in reservations):
            raise Blocked("Conflicting live branch ownership")
        reservations.append(job.paths)
        journal = workroot / str(job.number) / "state.json"
        if journal.exists():
            state = json.loads(journal.read_text(encoding="utf-8"))
            if state.get("fingerprint") != fingerprint(job):
                raise Blocked("A reserved issue changed; review ownership before dispatch")
            if name not in pr_branches and state.get("stage") in {"claimed", "committed", "pushed"}:
                resumes.append((job, state["base"]))
    # Every open queue PR must have a matching live reservation.
    if pr_branches - refs.keys():
        raise Blocked("Open PR without matching remote branch")
    completed = set()
    for dep in sorted({n for job in jobs for n in job.depends_on}):
        issue = api(root, f"repos/{REPO}/issues/{dep}")
        if issue.get("state") == "closed" and issue.get("state_reason") == "completed":
            completed.add(dep)
    for job in jobs:
        if (workroot / str(job.number) / "state.json").exists():
            excluded.add(job.number)
    return base, ci, jobs, reservations, resumes, excluded, completed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--work-root", type=Path)
    parser.add_argument("--execute", action="store_true")
    parser.add_argument("--watch", action="store_true")
    parser.add_argument("--breadth", type=int, default=8)
    parser.add_argument("--refinement", type=int, default=4)
    parser.add_argument("--max-starts", type=int, default=12)
    parser.add_argument("--minutes", type=int, default=180)
    parser.add_argument("--timeout", type=int, default=2700)
    parser.add_argument("--test-slots", type=int, default=2)
    args = parser.parse_args()
    limits = {"breadth": args.breadth, "refinement": args.refinement}
    if (not 0 <= args.breadth <= 8 or not 0 <= args.refinement <= 4
            or not 1 <= sum(limits.values()) <= 12 or not 1 <= args.max_starts <= 48
            or not 1 <= args.minutes <= 720 or not 60 <= args.timeout <= 7200
            or not 1 <= args.test_slots <= 4):
        parser.error("Invalid bounded execution limits")
    root = args.repo.resolve()
    workroot = (args.work_root or root.parent / ".mathematishia-workers").resolve()
    if workroot == root or root in workroot.parents or workroot in root.parents:
        parser.error("Work root must be a separate directory")
    if git(root, "remote", "get-url", "origin") not in {REMOTE, REMOTE.removesuffix(".git"), "git@github.com:" + REPO + ".git"}:
        raise Blocked("Unexpected repository remote")
    if git(root, "branch", "--show-current") != "main" or git(root, "status", "--porcelain"):
        raise Blocked("Use a clean local main checkout")
    if api(root, "user").get("login") != "RezSat":
        raise Blocked("GitHub account must be RezSat")
    if args.execute:
        for binary in ("codex", "cargo", "git", "gh"):
            if not shutil.which(binary):
                raise Blocked(f"Missing executable: {binary}")
        command(("codex", "login", "status"), root)
    common = Path(git(root, "rev-parse", "--path-format=absolute", "--git-common-dir"))
    deadline = time.monotonic() + args.minutes * 60
    starts = 0
    active = {}
    test_slots = threading.Semaphore(args.test_slots)
    with host_lock(common / "mathematishia-dispatch.lock"), concurrent.futures.ThreadPoolExecutor(max_workers=sum(limits.values())) as pool:
        while True:
            for number, (future, _) in list(active.items()):
                if future.done():
                    print(future.result(), flush=True)
                    del active[number]
            if ((workroot / "PAUSE").exists() or starts >= args.max_starts
                    or time.monotonic() >= deadline):
                break
            try:
                base, ci, jobs, reserved, resumes, excluded, completed = snapshot(root, workroot)
            except Blocked as error:
                print(f"Dispatch blocked: {error}", flush=True)
                if not args.watch:
                    break
                time.sleep(60)
                continue
            capacity = {kind: count - sum(j.kind == kind for _, j in active.values())
                        for kind, count in limits.items()}
            # Active local jobs reserve paths before their atomic remote claim appears.
            reserved += [j.paths for _, j in active.values()]
            choices = []
            for job, old_base in resumes:
                if job.number not in active and capacity[job.kind] > 0:
                    choices.append((job, old_base, True))
                    capacity[job.kind] -= 1
            choices += [(job, base, False) for job in
                        select(jobs, reserved, completed, capacity, excluded | active.keys())]
            choices = choices[:args.max_starts - starts]
            if not args.execute:
                print(json.dumps({"base": base, "ci": ci, "plan": [
                    {"issue": j.number, "kind": j.kind, "paths": j.paths, "resume": r}
                    for j, _, r in choices]}, indent=2))
                break
            for job, job_base, resume in choices:
                future = pool.submit(process_job, root, workroot, job, job_base,
                                     ci, args.timeout, test_slots, resume)
                active[job.number] = (future, job)
                starts += 1
            if not args.watch:
                break
            time.sleep(15 if active else 60)
        for future, _ in active.values():
            print(future.result(), flush=True)


if __name__ == "__main__":
    try:
        main()
    except (Blocked, OSError, ValueError, KeyError, subprocess.TimeoutExpired) as error:
        print(f"Dispatcher stopped: {error}", file=sys.stderr)
        sys.exit(1)
