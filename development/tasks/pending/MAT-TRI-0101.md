# MAT-TRI-0101 — Review exact symbolic inverse-angle periodic families

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem trigonometry; implementation slice; priority 72; complexity expert; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-NUM-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Draft scope sin(ax+b)=r, cos(ax+b)=r and tan(ax+b)=r, a rational nonzero, b admitted exact angle, rational r; output typed inverse angles only if exact branch representation approved. R, unrestricted real parameter k∈Z. Interval restriction separate.

## Mathematical and implementation specification
For sin |r|≤1 α=asin r∈[−π/2,π/2], families θ=α+2πk or π−α+2πk; collapse duplicates at r=±1. cos |r|≤1 β=acos r∈[0,π], θ=±β+2πk (dedup endpoints); tan γ=atan r∈(−π/2,π/2), θ=γ+πk. Map x=(θ−b)/a. Verify range, monotonic branch theorem, exhaustiveness and nonzero a, pole exclusions. No floating equality/dedup.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/trigonometry.rs`
- `crates/kernel/src/analytic_semantics.rs`
- `crates/kernel/src/problem_result/wire/school.rs`

### Exclusive proposed ownership
- `crates/kernel/src/trigonometry.rs`
- `crates/kernel/tests/inverse_angle_periodic.rs`

## Independent verification
**Positive / boundary:** sin x=1/3 =>asin(1/3)+2πk or π−asin(1/3)+2πk; cos x=2 no real solutions; tan(2x)=2 =>(atan(2)+πk)/2.

**Negative / degeneracy / adversarial:** a=0 separate constant relation (outside slice), r=±1 duplicate, sin r outside range, forged branch, missing family, poles; no approximate interval enumeration.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-011: [original dossier](../../research/07_TRIGONOMETRY.md) — complete affine periodic solving over R
- ALG-012: [original dossier](../../research/07_TRIGONOMETRY.md) — trigonometric identity verification
- ALG-072: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — inverse trigonometric and parametric equation sets
