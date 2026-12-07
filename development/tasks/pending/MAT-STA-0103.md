# MAT-STA-0103 — Exact rational descriptive mean and variance

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem statistics; implementation slice; priority 75; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned list of 1..256 rationals, return exact n,sum,mean,population variance and sample variance if n≥2. No standard deviation approximation, missing values, weighted or inferential statistics.

## Mathematical and implementation specification
Compute S=sum x, Q=sum x², mean=S/n, central sum=Q−S²/n. Population divide n; sample divide n−1 only for n≥2. Verify independent centered sum ∑(x−mean)² equals central sum and nonnegativity. Exact arithmetic avoids cancellation roundoff; still bound bits. Empty invalid; n=1 sample undefined.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/mathema/src/number.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/descriptive_statistics.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/exact_moments.rs`

## Independent verification
**Positive / boundary:** [1,2,3] mean2, population variance2/3, sample1; [−2,2] mean0,pop4,sample8; constant variance0.

**Negative / degeneracy / adversarial:** empty list, n=1 sample undefined, huge rational growth, forged negative variance or sample denominator, no silently dropped values.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-032: [original dossier](../../research/14_PROBABILITY_STATISTICS.md) — stable moments, regression, inference contracts
- ALG-075: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — statistical inference, regression and estimation
