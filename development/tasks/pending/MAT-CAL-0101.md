# MAT-CAL-0101 — Exact decomposition for three to eight distinct rational simple poles

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem calculus; implementation slice; priority 91; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-CAL-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Real univariate rational source N/D with verified D=a product(x-ri), 3..8 distinct rational roots, nonzero a, numerator/denominator within existing budgets. Keep existing two-pole route; no repeated/irreducible factors. New result has bounded Vec of terms; not a public route yet.

## Mathematical and implementation specification
Polynomial divide N=DQ+R. For every distinct ri compute ci=R(ri)/D′(ri). Verify D factor product and exact recomposition R=sum ci D/(x-ri); derivative of integral(Q)+sum ci log|x-ri| equals N/D on original source domain; preserve all original denominator zeros, even canceled ones. One arbitrary constant per connected component. O(k²) polynomial work plus rational bit growth; apply context limits before multiplication.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/elementary_integration/partial_fractions.rs`
- `crates/kernel/src/polynomial.rs`
- `crates/kernel/src/rational_function.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/elementary_integration/partial_fractions.rs`
- `crates/kernel/tests/multi_simple_poles.rs`

## Independent verification
**Positive / boundary:** 1/[x(x-1)(x+1)] has residues (-1,1/2,1/2) at 0,1,-1. (x^3+1)/[x(x-1)(x+1)] quotient 1 and proper remainder x+1. Check by exact recomposition and derivative.

**Negative / degeneracy / adversarial:** Duplicate pole, missing factor, wrong residue, zero denominator, canceled hole, 9 poles, nonrational root, resource blow-up. No partial result advertised complete.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-016: [original dossier](../../research/08_CALCULUS.md) — partial fractions and Hermite reduction (priority #152)
- ALG-055: [original dossier](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md) — general real rational integration via exact partial fractions
