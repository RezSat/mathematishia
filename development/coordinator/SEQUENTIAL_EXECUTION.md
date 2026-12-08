# Sequential engineering handoff — issue #185

This is a read-only guide for the owner and independently assigned agents. It does not run, claim, schedule, deploy or merge anything. The owner scope contract supersedes historical dispatcher/provider/worker requirements. All mathematical, source, safety, review and release gates remain mandatory.

## Where to start

The planning library contains 839 task records, 289 proposed operation contracts and 157 extended mathematical scope records, alongside the unchanged 337 original requirements. These are not 839 proven implementations. The registry, not task count or the order of files, is authoritative for readiness.

**First assignment: MAT-RES-0001, independent research-import acceptance.** The coordinator re-read all 55 original archive members without executing them, computed Git blob IDs, and matched every member to its recorded manifest ID and exact development/research path at f7bbe6308a93a08aec303fd1a0f7aa316df97bf7. Archive SHA-256: 4643c6738749f88596525ee9d6672b7086d924d325bd347112cabb4b94ee33a6. The separately imported directive matches manifest blob e455cc86d097c3f270cd356d95c93e8a8b269791 in the same tree. This is coordinator evidence, not independent acceptance. Assign a separate authorized reviewer to verify archive path/size/SHA-256 and committed content, provenance/license/secret checks, exact integration and CI. Do not rerun imported scripts. If successful, owner records the evidence and completion through a reviewed PR.

Then, in dependency order (re-read live registry before assignment):

1. MAT-AUD-0001: verify current source and route inventory against actual main. Use the existing audit and do not rebuild a stale inventory. Inspect crates/mathema/src/definedness.rs, number/rational.rs; crates/kernel/src/context.rs, budget.rs, exact_matrix.rs, proof_graph.rs, step_records.rs, problem_result.rs and problem_result/wire/solution.rs; frontend public dispatch; crates/cli/PARITY.md and crates/python/README.md. Record exact symbols, tests, unsupported branches, source SHA, and actual local Rust checks. Do not count CI as a local run. Verify (x²−1)/(x−1) retains x≠1, x/x retains its guard, forged completeness and proof rejection, bounded resource failure. Deliver the audit required by the existing spec, not implementation.
2. MAT-SEM-0001 and MAT-VER-0001: independently review the domain/result and acceptance contracts, respectively. Confirm source binding, exact/approximate/partial/empty distinctions, proof-custody boundary, live branch rules and distinct review authority. For acceptance, test a stale SHA and invalid reviewer as well as a valid review. No new worker system is needed.
3. MAT-ALG-0001: review coefficient rings, field identity, normalization and exact conversion with existing source. Distinguish same polynomial with different selected roots, prime fields of different characteristics, and rational canonicalization. Adopt existing checked representations rather than duplicating them.
4. MAT-NUM-0001: review numerical enclosure contract, exact rational outward arithmetic, endpoint semantics and cumulative precision/work limits. Backend changes require reviewed portability/license evidence. Reject uncertified point approximations.
5. Review and admit the next individually scoped tasks. After those foundation prerequisites complete, MAT-NTH-0201 and MAT-ARI-0202 are concrete early candidates; MAT-NTH-0202/0203 and MAT-ARI-0201 follow verified Euclidean arithmetic. Numeric intervals MAT-NUM-0101 precede certified pi/log MAT-NUM-0201/0202. MAT-API-0601 is the shared operation-wire bootstrap and has its own additional prerequisites. Do not assume any of these is currently implementation_ready.

## One assignment at a time

An owner-assigned review agent reads one task, its prerequisites, referenced research and actual current source; it may propose corrections, narrow unjustified bounds, identify verified prerequisite evidence, and prepare implementation-admission review. A separate owner-authorized reviewer verifies the actual admission evidence. A code implementation agent may start only when the live record is implementation_ready with its mandatory dependencies completed. If not ready, return the blocker or perform only the explicitly assigned research/review scope. No agent needs to read all 839 specifications.

For each implementation: pin main and specification version/digest; verify actual signatures and owned paths; write native Rust kernel and private checked result/certificate where applicable; independently derive positive/negative/boundary/metamorphic/adversarial fixtures; enforce cumulative resource limits; run actual cargo fmt/check/clippy/test --workspace as prescribed; expose only admitted operation; open focused PR and report actual evidence. The authorized independent reviewer checks theorem hypotheses, source binding, soundness/completeness and results. Owner controls final integration and records exact-head/post-merge checks. No self-approval, no status promotion from planning or a passing structural validator alone.

## Operation-level route work

The operation catalog points to the individual parity task via parity_task. MAT-API-0601 covers the shared reference operation. MAT-API-2001–2288 each cover one other operation. These children depend on their own kernel(s) and shared adapter prerequisites, not on family completion. The old family task is now integration-only and depends on its children; the catalog preserves family_integration_task. No duplicate implementation. The owner serializes edits to shared registry, wire, docs and adapter paths.

## Read-only task selection

From an authorized checkout, the following Python snippet only reads the schema-v1 shards. It validates prerequisite IDs and topologically sorts by readiness-independent priority among available nodes; this is a dependency order, not an automatic assignment or permission to code.

```python
import json
from pathlib import Path

tasks = {}
for path in sorted(Path("development/task-index").glob("*.json")):
    for task in json.loads(path.read_text(encoding="utf-8"))["tasks"]:
        key = task["id"]
        if key in tasks:
            raise ValueError(f"duplicate {key}")
        tasks[key] = task
active = {k: t for k, t in tasks.items() if t["status"] != "superseded"}
for k, t in active.items():
    for dep in t["depends_on"]:
        if dep not in active:
            raise ValueError(f"{k}: missing or superseded dependency {dep}")
pending = set(active)
order = []
while pending:
    roots = [k for k in pending if not (set(active[k]["depends_on"]) & pending)]
    if not roots:
        raise ValueError("dependency cycle")
    k = min(roots, key=lambda x: (-active[x]["priority"], x))
    pending.remove(k)
    order.append(k)
completed = {k for k, t in active.items() if t["status"] == "completed"}
eligible = [k for k in order
            if active[k]["status"] == "implementation_ready"
            and set(active[k]["depends_on"]) <= completed]
review_candidates = [k for k in order
                     if k not in completed
                     and set(active[k]["depends_on"]) <= completed]
print("Eligible for owner assignment:", eligible[:10])
print("Dependency-unblocked review candidates, not coding permission:",
      review_candidates[:10])
```

A new dependency or change to acceptance belongs in a reviewed planning PR. A failing or unverified prerequisite stays blocked. No claim of independent acceptance, implemented functionality, full market parity, or general CAD/Risch completeness follows from this library.

## Release progression

Use the existing release specifications and original requirement ledger, not a new orchestration layer. First make school/university exact arithmetic, algebra, equations, calculus, probability and teaching reliable and publicly usable; then broaden certified numerical/linear algebra, multivariate, differential equations, special functions, scientific applications and scalable algorithms. Advanced research cases (e.g. full general CAD, unrestricted elementary integration, broader analytic continuation) remain explicitly bounded or blocked until theorem review. A product release claim requires measured coverage, installed CLI/Python parity, held-out correctness, resource and benchmark evidence, and published limitations. No unsupported result advertised as complete.
