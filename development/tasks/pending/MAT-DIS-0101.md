# MAT-DIS-0101 — Certified shortest paths for finite nonnegative weighted graphs

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem discrete; implementation slice; priority 71; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned directed graph with 1..64 numbered vertices, ≤256 edges, exact nonnegative rational weights; one source. Return distance or unreachable plus predecessor witness. No negative-weight algorithm or arbitrary graph parsing.

## Mathematical and implementation specification
Deterministic Dijkstra: min tentative distance with vertex ID tie-break, relax outgoing edges, finalize once. Check each reachable vertex has simple predecessor chain to source with exact path length; triangle inequality d(v)≤d(u)+w for every edge from reachable u, closure implies unreachable vertices truly inaccessible. Nonnegative weights and finite graph ensure termination. Check arithmetic budget.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/mathema/src/number.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/graph_algorithms.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/shortest_paths.rs`

## Independent verification
**Positive / boundary:** edges 0→1=2,0→2=5,1→2=1 => d=(0,2,3); disconnected vertex unreachable; zero edges allowed; equal-length ties deterministic.

**Negative / degeneracy / adversarial:** negative weight invalid, missing predecessor, predecessor cycle, forged too-small/large distance, unreachable with edge from reachable, vertex/edge cap. No probabilistic graph claims.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-034: [original dossier](../../research/15_ADVANCED_MATHEMATICS.md) — discrete graph algorithms and verification
- ALG-077: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — integer equations, finite groups and graph algorithms
