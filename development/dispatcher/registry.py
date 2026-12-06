"""Strict, dependency-free validator for the repository task library.

Task metadata is immutable during a controller run. Runtime claims belong in SQLite,
not in Git or worker-written status files. Python 3.10+; no engine dependency.
"""
from __future__ import annotations

import hashlib
import json
import re
from dataclasses import dataclass
from pathlib import Path
from typing import Any

ID = re.compile(r"MAT-[A-Z][A-Z0-9]*-[0-9]{4,8}\Z")
SHA = re.compile(r"[0-9a-f]{40}\Z")
DIGEST = re.compile(r"[0-9a-f]{64}\Z")
PART = re.compile(r"[A-Za-z0-9_.-]+\Z")
STATUSES = frozenset("research_required research_in_progress specification_drafted specification_reviewed implementation_ready claimed in_progress verification_pending integration_pending completed blocked superseded".split())
TYPES = frozenset("research architecture implementation verification integration documentation".split())
FIELDS = frozenset("id title subsystem type priority complexity capability status spec_version issue depends_on research_ids contracts spec owns risk blockers".split())
OPTIONAL = frozenset({"review", "completion"})
WINDOWS_RESERVED = frozenset({"CON", "PRN", "AUX", "NUL", *(f"COM{i}" for i in range(1, 10)), *(f"LPT{i}" for i in range(1, 10))})
# Workers cannot change controller policy, task state, or protected acceptance keys.
# A qualified coordinator changes these in a separate reviewed PR.
PROTECTED = ("development/dispatcher", "development/task-index", "development/task-schema", "development/coordinator", "development/research", "development/research-import-manifest.json", "development/verification", "development/standards", "development/contracts", "development/architecture", "development/workers", "development/tasks", ".github", "tests/independent_qa", "tests/problem_corpus")

class InvalidRegistry(ValueError):
    pass


def strict_json(path: Path) -> Any:
    def unique(pairs):
        obj = {}
        for k, v in pairs:
            if k in obj:
                raise InvalidRegistry(f"duplicate JSON member {k!r} in {path}")
            obj[k] = v
        return obj
    if path.stat().st_size > 20_000_000:
        raise InvalidRegistry(f"JSON too large: {path}")
    return json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique, parse_constant=lambda x: (_ for _ in ()).throw(InvalidRegistry(f"nonfinite JSON number: {x}")))


def path_parts(value: str) -> tuple[str, ...]:
    if not isinstance(value, str) or len(value) > 1024 or not value:
        raise InvalidRegistry(f"invalid path: {value!r}")
    parts = value.split("/")
    if any(not PART.fullmatch(p) or p in (".", "..") or p.endswith(".") or p.split(".")[0].upper() in WINDOWS_RESERVED or p.casefold() == ".git" for p in parts):
        raise InvalidRegistry(f"unsafe or nonportable path: {value!r}")
    return tuple(p.casefold() for p in parts)


def overlaps(a: str, b: str) -> bool:
    p, q = path_parts(a), path_parts(b)
    return p[:len(q)] == q or q[:len(p)] == p


def contains(owner: str, child: str) -> bool:
    p, q = path_parts(owner), path_parts(child)
    return q[:len(p)] == p and child.split("/")[:len(p)] == owner.split("/")


def checked_path(root: Path, value: str, *, existing: bool = False) -> Path:
    path_parts(value)
    path = root
    for part in value.split("/"):
        path = path / part
        if path.is_symlink():
            raise InvalidRegistry(f"symlink not allowed in task path: {value}")
    if existing and not path.is_file():
        raise InvalidRegistry(f"missing file: {value}")
    return path


def strings(obj: dict, key: str, *, nonempty: bool = False) -> list[str]:
    v = obj.get(key)
    if not isinstance(v, list) or any(not isinstance(x, str) or not x.strip() for x in v) or len(set(v)) != len(v) or (nonempty and not v):
        raise InvalidRegistry(f"invalid {key} for {obj.get('id')}")
    return v


def digest_files(root: Path, paths: list[str]) -> str:
    h = hashlib.sha256()
    for path in sorted(set(paths)):
        data = checked_path(root, path, existing=True).read_bytes()
        h.update(path.encode() + b"\0" + hashlib.sha256(data).digest())
    return h.hexdigest()


@dataclass(frozen=True)
class Registry:
    root: Path
    tasks: dict[str, dict]
    revision: str

    def topological(self) -> list[str]:
        # Kahn's algorithm, no recursive depth limit for large registries.
        import heapq
        degree = {i: len(t["depends_on"]) for i, t in self.tasks.items()}
        successors = {i: [] for i in self.tasks}
        for i, task in self.tasks.items():
            for d in task["depends_on"]:
                if d not in degree:
                    raise InvalidRegistry(f"{i}: missing dependency {d}")
                successors[d].append(i)
        queue = [i for i, n in degree.items() if not n]
        heapq.heapify(queue)
        result = []
        while queue:
            i = heapq.heappop(queue)
            result.append(i)
            for n in successors[i]:
                degree[n] -= 1
                if degree[n] == 0:
                    heapq.heappush(queue, n)
        if len(result) != len(degree):
            raise InvalidRegistry("dependency cycle: " + ", ".join(sorted(i for i, n in degree.items() if n)[:20]))
        return result

    def ordered(self) -> list[dict]:
        return sorted(self.tasks.values(), key=lambda t: (-t["priority"], t["id"]))


def known_research(root: Path) -> tuple[set[str], list[str]]:
    research = root / "development/research"
    paths = ["development/research/algorithm_catalog.json", "development/research/architecture_questions.json", "development/research/26_RESEARCH_GAPS.md", "development/research/capability_matrix.json"]
    alg = strict_json(checked_path(root, paths[0], existing=True))
    arch = strict_json(checked_path(root, paths[1], existing=True))
    ids = {x["id"] for x in alg["algorithms"]} | {x["id"] for x in arch["questions"]}
    for path in paths[2:]:
        ids.update(re.findall(r"\b(?:G|F)-[0-9]{3}\b", checked_path(root, path, existing=True).read_text(encoding="utf-8")))
    return ids, paths


def load(root: Path) -> Registry:
    root = root.resolve(strict=True)
    files = sorted((root / "development/task-index").glob("*.json"))
    if not files:
        raise InvalidRegistry("no registry shards")
    research_ids, research_paths = known_research(root)
    tasks: dict[str, dict] = {}
    tracked = research_paths[:]
    for f in files:
        rel = f.relative_to(root).as_posix()
        tracked.append(rel)
        shard = strict_json(checked_path(root, rel, existing=True))
        if not isinstance(shard, dict) or shard.get("schema_version") != 1 or not isinstance(shard.get("tasks"), list):
            raise InvalidRegistry(f"invalid shard {f}")
        for task in shard["tasks"]:
            if not isinstance(task, dict) or FIELDS - task.keys() or task.keys() - FIELDS - OPTIONAL:
                raise InvalidRegistry(f"invalid task fields in {f}")
            ident = task["id"]
            if not isinstance(ident, str) or not ID.fullmatch(ident) or ident in tasks:
                raise InvalidRegistry(f"duplicate or invalid ID: {ident}")
            for k in ("title", "subsystem"):
                if not isinstance(task[k], str) or not task[k].strip():
                    raise InvalidRegistry(f"invalid {k} for {ident}")
            if task["type"] not in TYPES or task["status"] not in STATUSES or task["complexity"] not in ("small", "medium", "large", "expert") or task["risk"] not in ("low", "medium", "high"):
                raise InvalidRegistry(f"invalid task enum: {ident}")
            if type(task["priority"]) is not int or not 0 <= task["priority"] <= 100 or type(task["spec_version"]) is not int or task["spec_version"] <= 0:
                raise InvalidRegistry(f"invalid priority/version: {ident}")
            if task["issue"] is not None and (type(task["issue"]) is not int or task["issue"] <= 0):
                raise InvalidRegistry(f"invalid issue: {ident}")
            for k in ("depends_on", "research_ids", "contracts", "owns", "blockers", "capability"):
                strings(task, k, nonempty=k == "capability")
            if ident in task["depends_on"] or any(not ID.fullmatch(x) for x in task["depends_on"]):
                raise InvalidRegistry(f"invalid dependencies: {ident}")
            if set(task["research_ids"]) - research_ids:
                raise InvalidRegistry(f"unknown research IDs: {ident} {set(task['research_ids']) - research_ids}")
            for path in task["owns"]:
                checked_path(root, path)
            if len({path_parts(p) for p in task["owns"]}) != len(task["owns"]):
                raise InvalidRegistry(f"case-colliding ownership: {ident}")
            for path in task["contracts"]:
                checked_path(root, path, existing=True)
                tracked.append(path)
            if task["spec"] is not None:
                checked_path(root, task["spec"], existing=True)
                tracked.append(task["spec"])
            if task["status"] in {"specification_reviewed", "implementation_ready"}:
                review = task.get("review")
                if not task["spec"] or not task["owns"] or task["blockers"] or not isinstance(review, dict):
                    raise InvalidRegistry(f"reviewed/ready task lacks spec, ownership or review: {ident}")
                evidence = review.get("evidence")
                if not isinstance(review.get("reviewer"), str) or not review["reviewer"].strip() or not isinstance(evidence, str):
                    raise InvalidRegistry(f"missing reviewer/evidence: {ident}")
                checked_path(root, evidence, existing=True)
                tracked.append(evidence)
                if review.get("spec_digest") != digest_files(root, [task["spec"], *task["contracts"]]):
                    raise InvalidRegistry(f"stale specification review: {ident}")
                if task["status"] == "implementation_ready" and any(overlaps(p, q) for p in task["owns"] for q in PROTECTED):
                    raise InvalidRegistry(f"worker ownership overlaps protected path: {ident}")
            if task["status"] == "completed":
                comp = task.get("completion")
                if not isinstance(comp, dict) or not isinstance(comp.get("merge_sha"), str) or not SHA.fullmatch(comp["merge_sha"]) or type(comp.get("pr")) is not int or comp["pr"] <= 0 or not isinstance(comp.get("evidence"), str):
                    raise InvalidRegistry(f"completed record lacks integration evidence: {ident}")
                checked_path(root, comp["evidence"], existing=True)
                tracked.append(comp["evidence"])
            tasks[ident] = task
    result = Registry(root, tasks, digest_files(root, tracked))
    result.topological()
    return result
