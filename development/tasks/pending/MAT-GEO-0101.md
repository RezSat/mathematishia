# MAT-GEO-0101 — Expose existing verified exact vector operations

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem geometry; implementation slice; priority 92; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Only expose native ExactVector::dot, squared_distance, cross, projection_onto, parallel_directions with original bound and native error mapping. Confirm missing route first; do not reimplement math. Proposed shared typed wire operation names require review.

## Mathematical and implementation specification
Parse rational coordinates, use native dimension/budget checks, invoke existing method then verifier where available; cross-check parallel via all 2x2 minors and zero-vector policy. Encode exact rational components and distinct degeneracy. CLI/Python matched fixtures.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/exact_matrix.rs`
- `crates/cli/src/lib.rs`
- `crates/python/src/lib.rs`
- `crates/cli/PARITY.md`

### Exclusive proposed ownership
- `crates/cli/src/lib.rs`
- `crates/python/src/lib.rs`
- `crates/kernel/src/problem_result/wire/solution.rs`
- `crates/kernel/tests/vector_public_routes.rs`

## Independent verification
**Positive / boundary:** dot([1,2,3],[4,-1,2])=8; e1×e2=e3; squared distance [(1,2),(4,6)]=25; project (3,4) onto (1,0)=(3,0); (1,2) parallel (2,4).

**Negative / degeneracy / adversarial:** dimension mismatch, cross outside 3D, projection onto zero, zero-vector direction classification, forged vector or numeric floats; existing matrix routes unchanged.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-029: [original dossier](../../research/13_GEOMETRY.md) — rational vectors and affine intersections
- ALG-041: [original dossier](../../research/19_INPUT_OUTPUT_SYSTEMS.md) — exact output and wire contracts
- ALG-070: [original dossier](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md) — exact Euclidean/coordinate geometry and robust predicates
