# MAT-MVC-0102 — Classify stationary point of exact two-variable quadratic

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem multivariate; implementation slice; priority 69; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-MVC-0101. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Total real quadratic in x,y, rational coefficients. Classify unique stationary point when Hessian nonsingular; if singular return affine stationary set or no stationary point with no unsupported global classification. No general nonlinear critical-point solver.

## Mathematical and implementation specification
Solve H z=−linear by existing exact matrix solve. For symmetric 2x2 H, det>0,H11>0 strict min, det>0,H11<0 strict max, det<0 saddle; det=0 not unique, classify only if separately proved. Verify gradient zero, exact matrix solution and quadratic difference 1/2 δᵀHδ. Completeness for nonsingular linear stationary equations.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/exact_matrix.rs`
- `crates/kernel/src/multivariate_polynomial.rs`

### Exclusive proposed ownership
- `crates/kernel/src/multivariate_calculus.rs`
- `crates/kernel/tests/quadratic_stationary.rs`

## Independent verification
**Positive / boundary:** f=x²+2y²−2x+4y =>(1,−1), min f=−3; f=x²−y² saddle at(0,0); f=x² has stationary line x=0.

**Negative / degeneracy / adversarial:** Singular inconsistent f=x, missing affine set, forged det sign, nonquadratic, restricted domain, too-large coefficients.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-018: [original dossier](../../research/09_MULTIVARIATE_MATHEMATICS.md) — multivariate derivatives and stationary-point classification
- ALG-019: [original dossier](../../research/09_MULTIVARIATE_MATHEMATICS.md) — constrained extrema and coordinate transformations
- ALG-066: [original dossier](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md) — multivariate differentiation, constrained extrema and coordinate transformations
