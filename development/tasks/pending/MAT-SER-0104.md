# MAT-SER-0104 — Exact Gamma and Beta at positive integer arguments

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem series; implementation slice; priority 69; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned module, positive integers m,n≤64. Γ(n)=(n−1)!; B(m,n)=(m−1)!(n−1)!/(m+n−1)!. No general special function, analytic continuation, negative values or gamma half-integer representation.

## Mathematical and implementation specification
Compute factorial by bounded multiplication and cancellation for rational beta. Verify positive domain, factorial recurrence, beta symmetry and exact identity against independent small integral expansion (1−t)^(n−1). Scalar budget before products. Return exact rational.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/mathema/src/number.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/special_values.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/special_integer_values.rs`

## Independent verification
**Positive / boundary:** Γ(1)=1, Γ(5)=24; B(2,3)=1/12; B(1,4)=1/4; symmetry B(3,2)=1/12.

**Negative / degeneracy / adversarial:** n≤0 outside admitted domain (pole at nonpositive integer for Γ), n>64, forged factorial, noninteger unsupported; no universal Gamma evaluation.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-023: [original dossier](../../research/10_SERIES_AND_TRANSFORMS.md) — Gamma/Beta exact values and numerical branch requirements
- ALG-065: [original dossier](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md) — Laplace, Fourier and special-function algorithms with domains
