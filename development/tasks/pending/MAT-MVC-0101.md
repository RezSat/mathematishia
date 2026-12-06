# MAT-MVC-0101 — Exact gradient and Hessian of rational multivariate polynomials

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem multivariate; implementation slice; priority 77; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned typed gradient/Hessian for polynomials in ordered list of 1..4 variables, bounded degree≤16, terms≤64, Q coefficients. Audit existing derivative methods; reuse exact polynomial representation, no arbitrary analytic functions.

## Mathematical and implementation specification
For term c x^α and coordinate i, derivative c α_i x^(α−e_i) if α_i>0; apply twice for Hessian. Preserve explicit variable order, zero rows and symmetry. Verify each derivative via independent coefficient rule/reconstruction, compare mixed entries; context resource bounds. Return polynomial vector/matrix, not float.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/multivariate_polynomial.rs`
- `crates/kernel/src/multivariate_expr.rs`
- `crates/kernel/src/differentiate_expr.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/multivariate_calculus.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/polynomial_gradient_hessian.rs`

## Independent verification
**Positive / boundary:** f=x²y+3y², ∇=(2xy,x²+6y), H=[[2y,2x],[2x,6]]; constant gradient zero; variable absent derivative0.

**Negative / degeneracy / adversarial:** duplicate variables, invalid exponent, too many terms, forged mixed partial, mismatched order, source nonpolynomial; do not interpret symbolic matrix numerical eigenvalues.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-018: [original dossier](../../research/09_MULTIVARIATE_MATHEMATICS.md) — multivariate derivatives and stationary-point classification
- ALG-066: [original dossier](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md) — multivariate differentiation, constrained extrema and coordinate transformations
