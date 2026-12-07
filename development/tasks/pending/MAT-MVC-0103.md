# MAT-MVC-0103 — Exact double polynomial integrals over rational rectangles

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem multivariate; implementation slice; priority 68; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-MVC-0101. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Real total rational polynomial p(x,y), finite rational rectangle a≤b,c≤d, degree≤16 terms≤64. No arbitrary regions, variable bounds, Jacobian transform or singular integrands.

## Mathematical and implementation specification
For c_ij x^i y^j use c_ij (b^(i+1)−a^(i+1))/(i+1) (d^(j+1)−c^(j+1))/(j+1); sum exact. Verify via independent iterated symbolic integration and source totality. Empty-width rectangle zero, reversed bounds invalid initially; check work and scalar limits.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/multivariate_polynomial.rs`
- `crates/kernel/src/integration.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/multivariate_calculus.rs`
- `crates/kernel/tests/rectangle_integral.rs`

## Independent verification
**Positive / boundary:** ∫_[0,1]×[0,2] xy=1; ∫_[0,1]×[0,1] (x²+y)=5/6; zero-width0.

**Negative / degeneracy / adversarial:** Nonpolynomial, reversed bounds, exponent resource, forged coefficient or bounds; no general Fubini on undefined region.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-019: [original dossier](../../research/09_MULTIVARIATE_MATHEMATICS.md) — constrained extrema and coordinate transformations
- ALG-066: [original dossier](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md) — multivariate differentiation, constrained extrema and coordinate transformations
