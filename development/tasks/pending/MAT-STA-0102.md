# MAT-STA-0102 — Exact binomial PMF and finite CDF

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem statistics; implementation slice; priority 76; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-STA-0101. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Binomial n≤128, rational p∈[0,1], integer k. Exact PMF/CDF with tails 0 or1 outside support; define endpoint distributions p=0 or1 explicitly; no continuous distributions/quantiles.

## Mathematical and implementation specification
PMF C(n,k)p^k(1−p)^(n−k) for 0≤k≤n, endpoints handled by degenerate distribution to avoid 0^0 ambiguity. CDF sum from 0..min(k,n), exact bounded operations; verify total1 by binomial theorem and recurrence/sum, not numeric approximation. Check all probability values in [0,1].

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/discrete_probability.rs (planned by prerequisite)`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/discrete_probability.rs`
- `crates/kernel/tests/binomial_probability.rs`

## Independent verification
**Positive / boundary:** n=3,p=1/2 PMF(k=2)=3/8, CDF(k=1)=1/2; n=0 point mass0; p=1 mass n.

**Negative / degeneracy / adversarial:** p<0/>1 invalid, n<0, n>128 resource, k outside support semantics, forged probabilities >1, approximate rounding. No statistical inference.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-031: [original dossier](../../research/14_PROBABILITY_STATISTICS.md) — discrete distributions and combinatorics
- ALG-074: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — distributions, tails and exact probability
