# MAT-CAL-0102 — Exact integration for one rational pole of order three through eight

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem calculus; implementation slice; priority 90; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-CAL-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Real N/[a(x-r)^m] with one rational r, nonzero a, 3≤m≤8 and bounded degrees/bits. Preserve existing order-two implementation. No mixed poles or irreducible factors.

## Mathematical and implementation specification
Divide polynomial part Q; expand R(r+t)=sum b_j t^j, j<m by binomial shift or repeated exact derivative/factorial. Residue for t^-k = b_(m-k)/a. Integrate k=1 as c log|t|, k≥2 as c t^(1-k)/(1-k). Verify denominator power and polynomial recomposition; differentiate each exact term independently; retain original guards and component constants.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/elementary_integration/partial_fractions.rs`
- `crates/kernel/src/polynomial.rs`

### Exclusive proposed ownership
- `crates/kernel/src/elementary_integration/partial_fractions.rs`
- `crates/kernel/tests/higher_repeated_pole.rs`

## Independent verification
**Positive / boundary:** ∫1/(x-2)^3=-1/[2(x-2)^2]+C; ∫(x+1)/(x-2)^3=-1/(x-2)-3/[2(x-2)^2]+C. Exact derivative and source exclusion x≠2.

**Negative / degeneracy / adversarial:** m=2 should reuse old strategy, m=9 resource/unsupported, repeated factor mismatch, missing log term, forged coefficient, canceled zero guard. No arbitrary general integration.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-016: [original dossier](../../research/08_CALCULUS.md) — partial fractions and Hermite reduction (priority #152)
- ALG-055: [original dossier](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md) — general real rational integration via exact partial fractions
- ALG-056: [original dossier](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md) — Hermite reduction over characteristic-zero rational functions
