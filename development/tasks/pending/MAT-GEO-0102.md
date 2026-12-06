# MAT-GEO-0102 — Exact intersection of two affine lines in the plane

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem geometry; implementation slice; priority 71; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned 2D rational parametric lines p+t u, q+s v with nonzero direction vectors. Classify unique intersection, parallel distinct, coincident. Degenerate zero direction invalid (point case future).

## Mathematical and implementation specification
det(u,v) nonzero ⇒ t=det(q−p,v)/det(u,v), s=det(q−p,u)/det(u,v); compute point, verify both parameter equations and nonzero determinant. If det zero, det(q−p,u)=0 iff coincident, else parallel distinct. Verify exact rational identities and completeness of 2x2 system.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/exact_matrix.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/coordinate_geometry.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/affine_line_intersection.rs`

## Independent verification
**Positive / boundary:** p=(0,0),u=(1,1),q=(0,1),v=(1,−1)=>t=s=1/2, point(1/2,1/2). Horizontal distinct parallel; same line opposite direction coincident.

**Negative / degeneracy / adversarial:** zero directions, wrong determinant sign, forged parameter or point, dimensional mismatch; no irrational geometry or 3D skew lines.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-029: [original dossier](../../research/13_GEOMETRY.md) — rational vectors and affine intersections
- ALG-030: [original dossier](../../research/13_GEOMETRY.md) — geometric predicates and construction certificates
- ALG-070: [original dossier](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md) — exact Euclidean/coordinate geometry and robust predicates
