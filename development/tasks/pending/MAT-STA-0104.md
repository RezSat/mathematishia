# MAT-STA-0104 — Exact simple least-squares regression with intercept

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem statistics; implementation slice; priority 67; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-STA-0103. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
n=2..256 rational paired observations, ordinary unweighted regression y=α+βx; require Sxx>0. Return exact coefficients, residual SSE and degeneracy. No p-values, confidence intervals, numerical QR or causal claims.

## Mathematical and implementation specification
Compute means, Sxx=∑(x−x̄)², Sxy=∑(x−x̄)(y−ȳ); β=Sxy/Sxx, α=ȳ−βx̄. SSE=∑ residual². Verify normal equations ∑r=0 and ∑x r=0 and Sxx>0 ensures unique minimizer; exact checks; use context budget.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/exact_matrix.rs`
- `crates/kernel/src/descriptive_statistics.rs (planned by prerequisite)`

### Exclusive proposed ownership
- `crates/kernel/src/descriptive_statistics.rs`
- `crates/kernel/tests/exact_simple_regression.rs`

## Independent verification
**Positive / boundary:** x=(0,1,2),y=(1,3,5) =>α=1,β=2,SSE=0; x=(0,1,2),y=(1,2,1) =>α=4/3,β=0,SSE=2/3.

**Negative / degeneracy / adversarial:** all x same rank-deficient (explicit nonunique/unsupported), unequal lengths, forged SSE, n<2, resource. No inference assumptions hidden.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-028: [original dossier](../../research/12_LINEAR_ALGEBRA.md) — numerical least squares and stability
- ALG-032: [original dossier](../../research/14_PROBABILITY_STATISTICS.md) — stable moments, regression, inference contracts
- ALG-075: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — statistical inference, regression and estimation
