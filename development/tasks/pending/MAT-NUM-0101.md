# MAT-NUM-0101 — Exact rational closed-interval arithmetic reference kernel

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem numerics; implementation slice; priority 88; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-NUM-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned rational closed-interval type, finite rational endpoints l≤u, exact arithmetic. Only add, subtract, multiply, reciprocal/divide excluding zero; no floating backend, complex or unbounded interval sets.

## Mathematical and implementation specification
Use l/u bounds; add endpoints, subtract [l1-u2,u1-l2], product min/max 4 products, reciprocal [1/u,1/l] iff 0 outside interval. Use existing check_rational on intermediate/result, preflight bit limits. Verify exact endpoint formulas and ordering. Refuse non-admitted zero-crossing division; do not clip domain.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/mathema/src/number.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/certified_interval.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/certified_interval.rs`

## Independent verification
**Positive / boundary:** [1,2]×[-3,4]=[-6,8]; [2,3]^-1=[1/3,1/2]; [-3,-2]^-1=[-1/2,-1/3]; [1,1]+[2,2]=[3,3].

**Negative / degeneracy / adversarial:** l>u invalid, denominator [-1,1] or [0,0], forged too-narrow range, oversized rational; sampled points not proof of enclosure.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-037: [original dossier](../../research/17_NUMERICAL_METHODS.md) — interval and ball arithmetic
- ALG-059: [original dossier](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md) — exact interval and directed-rounding arithmetic
