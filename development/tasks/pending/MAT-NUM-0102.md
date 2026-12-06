# MAT-NUM-0102 — Dyadic enclosure for nonnegative rational square root

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem numerics; implementation slice; priority 86; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-NUM-0001, MAT-NUM-0101. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
For rational q≥0 and requested 1≤p≤256 bits, return dyadic interval containing sqrt(q), width ≤2^-p; exact if scaled radicand square. No complex branch or arbitrary transcendental backend.

## Mathematical and implementation specification
Find largest integer k with k² denominator(q) ≤ numerator(q) 2^(2p); use bounded integer sqrt of floor of ratio, then compare exact inequalities. If equality both endpoints k/2^p, else upper=(k+1)/2^p. Certify q between squared nonnegative endpoints and width; reject forged k. Check shift, products and scalar budget before allocation.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/mathema/src/number.rs`
- `crates/kernel/src/context.rs`
- `crates/kernel/src/analytic_semantics.rs`

### Exclusive proposed ownership
- `crates/kernel/src/certified_interval.rs`
- `crates/kernel/tests/sqrt_enclosure.rs`

## Independent verification
**Positive / boundary:** q=2,p=4 =>[22/16,23/16]=[11/8,23/16]; q=9/4,p=4=>[3/2,3/2]; q=0 exact.

**Negative / degeneracy / adversarial:** q<0 real undefined, p=0/p>256 refusal, huge shift, negative endpoint, forged upper; never treat interval midpoint as exact.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-059: [original dossier](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md) — exact interval and directed-rounding arithmetic
- ALG-060: [original dossier](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md) — certified elementary functions and constants
