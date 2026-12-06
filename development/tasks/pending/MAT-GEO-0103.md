# MAT-GEO-0103 — Exact orientation and segment intersection predicates

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem geometry; implementation slice; priority 66; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-GEO-0102. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Closed 2D rational segments including points; classify empty, singleton (endpoint or crossing), or collinear overlapping segment. No approximate epsilon or interactive geometry.

## Mathematical and implementation specification
orient(a,b,c)=sign det(b−a,c−a). For noncollinear segments use opposite orientation tests plus on-segment bounding boxes, compute exact intersection by reviewed line solver. For collinear use lexicographic endpoint interval overlap along nonconstant axis; point segments separate. Verify witness lies on both, and disjoint/overlap classification by exact determinant/order. Resource guard.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/coordinate_geometry.rs (planned by prerequisite)`
- `crates/kernel/src/exact_matrix.rs`

### Exclusive proposed ownership
- `crates/kernel/src/coordinate_geometry.rs`
- `crates/kernel/tests/segment_intersections.rs`

## Independent verification
**Positive / boundary:** [(0,0),(2,2)] crosses [(0,2),(2,0)] at(1,1); [0,2] horizontal overlaps [1,3] as [1,2]; shared endpoint single; two distinct points empty.

**Negative / degeneracy / adversarial:** collinear disjoint, zero-length, near-collinear rational tiny determinant, forged witness outside bounds, no floating tolerances.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-030: [original dossier](../../research/13_GEOMETRY.md) — geometric predicates and construction certificates
- ALG-070: [original dossier](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md) — exact Euclidean/coordinate geometry and robust predicates
