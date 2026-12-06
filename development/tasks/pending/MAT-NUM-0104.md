# MAT-NUM-0104 — Certified polynomial bisection with optional uniqueness

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem numerics; implementation slice; priority 80; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-NUM-0001, MAT-NUM-0101. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Univariate rational polynomial on finite rational bracket [a,b], requested positive rational width. Exact endpoint sign change or exact zero; only claim existence unless derivative interval excludes 0 or independent Sturm count certifies unique.

## Mathematical and implementation specification
Horner exact sign at endpoints/midpoint; if endpoint or midpoint root, return exact singleton; otherwise select opposite-sign half. Maintain [a,b] containment and sign invariant, bound iterations by width halving, resource check each evaluation. For uniqueness evaluate derivative over interval using exact interval Horner or existing certified root count; no same-sign no-root inference. Verify bracket, signs, width, continuity and optional uniqueness certificate.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/polynomial.rs`
- `crates/kernel/src/context.rs`
- `crates/kernel/src/sturm_count.rs`

### Exclusive proposed ownership
- `crates/kernel/src/certified_interval.rs`
- `crates/kernel/tests/certified_bisection.rs`

## Independent verification
**Positive / boundary:** x²-2 on [1,2], after 2 bisections [5/4,3/2], signs opposite, derivative positive; x-1 midpoint exact.

**Negative / degeneracy / adversarial:** x² on [-1,1] same signs not no roots; 1/x not polynomial and discontinuity; wrong bracket/width, derivative includes 0, overflow. No global completeness.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-007: [original dossier](../../research/06_EQUATION_SOLVING.md) — Sturm root isolation and multiplicities
- ALG-038: [original dossier](../../research/17_NUMERICAL_METHODS.md) — root finding and certified uniqueness
- ALG-061: [original dossier](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md) — numerical root-finding with existence, uniqueness and completeness
