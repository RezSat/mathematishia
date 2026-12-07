# MAT-SER-0102 — Bounded exact linear recurrence prefix and verification

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem series; implementation slice; priority 75; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Order d=1..8, rational coefficients and initial d terms, prefix length n=0..128; existing arithmetic/geometric ExactSequence prefix stays unchanged. Return exact prefix, not closed-form general recurrence solution.

## Mathematical and implementation specification
For k≥d compute a_k=sum_i c_i a_(k-i), bounded rational operations; verify initial segment and every recurrence independently, length and indexing. Empty prefix valid; n<d slices initial values. Resource guard before each intermediate product; no floats.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/polynomial.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/polynomial_series.rs`
- `crates/kernel/tests/linear_recurrence.rs`

## Independent verification
**Positive / boundary:** Fibonacci initial 0,1 coefficients1,1 n=6 =>0,1,1,2,3,5. a0=2, a1=3, recurrence a_n=2a_(n-1)-a_(n-2) =>2,3,4,5.

**Negative / degeneracy / adversarial:** d=0/mismatched coefficient length, forged term, n>128, huge growth, empty input. Do not claim characteristic-root solution.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-020: [original dossier](../../research/10_SERIES_AND_TRANSFORMS.md) — exact finite sequences and sums
- ALG-063: [original dossier](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md) — finite and symbolic sums, hypergeometric telescoping and recurrence verification
