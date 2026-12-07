# MAT-NUM-0105 — Certified composite Simpson for bounded rational polynomials

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem numerics; implementation slice; priority 72; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-NUM-0001, MAT-NUM-0101. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Finite interval [a,b], rational polynomial degree≤16, even 2≤n≤128, no improper integral; exact rational Simpson approximation and rigorous derivative error. Existing exact polynomial integrator used as independent comparison, not replaced.

## Mathematical and implementation specification
h=(b-a)/n, Q=h/3 weighted endpoint/odd/even sum. Bound M4=max abs interval-Horner f^(4) over [a,b]. E=(b-a)h^4 M4/180; return [Q-E,Q+E] and exact certificate. Check a≤b, a=b zero; reverse orientation handled only if reviewed. Verify weights, derivative interval and bound independently.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/polynomial.rs`
- `crates/kernel/src/context.rs`
- `crates/kernel/src/integration.rs`

### Exclusive proposed ownership
- `crates/kernel/src/certified_interval.rs`
- `crates/kernel/tests/simpson_enclosure.rs`

## Independent verification
**Positive / boundary:** x³ on [0,1], n=2 gives 1/4 exact; x⁴ n=2 yields 5/24, E=1/120 (exact integral1/5 lies on lower bound).

**Negative / degeneracy / adversarial:** Odd n, n=0, domain singularity, forged derivative bound, wrong panel count, excessive bits. No general adaptive heuristic error claim.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-039: [original dossier](../../research/17_NUMERICAL_METHODS.md) — interpolation, integration and optimization
- ALG-062: [original dossier](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md) — certified quadrature and numerical ODE building blocks
