# MAT-SER-0103 — Complete exact geometric-series convergence classification

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem series; implementation slice; priority 73; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Infinite sum sum_{k=0}∞ a r^k for exact rational a,r (not finite sequence prefix). Classify convergence completely in this family, with exact sum when convergent.

## Mathematical and implementation specification
If a=0 all terms zero regardless r (define r^0=1 in sequence convention). Else |r|<1 => finite partial sum a(1-r^n)/(1-r), limit a/(1-r), tail a r^n/(1-r). If |r|≥1 nonzero terms fail to tend to zero, diverges. Verify conditions and exact sum; no absolute/conditional confusion.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/polynomial.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/polynomial_series.rs`
- `crates/kernel/tests/geometric_series_convergence.rs`

## Independent verification
**Positive / boundary:** a=3,r=1/2=>6; a=3,r=-1/2=>2; a=0,r=2=>0; a=1,r=-1 divergent.

**Negative / degeneracy / adversarial:** r=1/−1 with nonzero a, forged convergence, nonrational ratio, oversized values; no other series test or decimal approximation.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-020: [original dossier](../../research/10_SERIES_AND_TRANSFORMS.md) — exact finite sequences and sums
- ALG-021: [original dossier](../../research/10_SERIES_AND_TRANSFORMS.md) — finite power series and convergence
- ALG-063: [original dossier](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md) — finite and symbolic sums, hypergeometric telescoping and recurrence verification
