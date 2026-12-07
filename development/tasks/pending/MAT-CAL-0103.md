# MAT-CAL-0103 — Review real irreducible quadratic partial-fraction primitive

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem calculus; implementation slice; priority 72; complexity expert; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-CAL-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Draft bounded slice: (Bx+C)/(ax²+bx+c), a>0, Δ=4ac-b²>0 rational perfect square initially, real total denominator. Reject if exact atan representation/derivative proof absent. No mixed/repeated quadratics.

## Mathematical and implementation specification
Write numerator λD′+μ, λ=B/(2a), μ=C-λb. Complete square; primitive λ log D + (2μ/sqrtΔ) atan((2ax+b)/sqrtΔ). Check exact derivative by rational identities and independently verify Δ>0 and source totality. If exact atan type missing, stop for architecture gate rather than invent encoding.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/elementary_integration/partial_fractions.rs`
- `crates/kernel/src/analytic_semantics.rs`

### Exclusive proposed ownership
- `crates/kernel/src/elementary_integration/partial_fractions.rs`
- `crates/kernel/tests/irreducible_quadratic_integral.rs`

## Independent verification
**Positive / boundary:** ∫1/(x²+1)=atan x; ∫(2x+3)/(x²+1)=log(x²+1)+3 atan x; derivative proves.

**Negative / degeneracy / adversarial:** Δ≤0, a=0, non-square Δ (initial bound), complex domain, forged Δ/scale, unrepresented atan. Do not approximate exact primitive.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-055: [original dossier](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md) — general real rational integration via exact partial fractions
- ALG-056: [original dossier](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md) — Hermite reduction over characteristic-zero rational functions
- ALG-060: [original dossier](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md) — certified elementary functions and constants
