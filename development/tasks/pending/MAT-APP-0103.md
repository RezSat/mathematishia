# MAT-APP-0103 — Exact constant-acceleration kinematics in one dimension

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem applied; implementation slice; priority 62; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-APP-0102. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned typed inputs x0,v0,a,t with exact rational quantities in compatible dimensions, t≥0. Compute v=v0+at, x=x0+v0t+at²/2. No arbitrary force model or inverse problem.

## Mathematical and implementation specification
Convert to canonical SI dimensions using reviewed units; exact arithmetic, derive acceleration as constant derivative and differentiate position polynomial to verify velocity and acceleration. Optionally verify v²−v0²=2a(x−x0), not sole check. Return exact quantities; resource guard.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/units.rs (planned by prerequisite)`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/mechanics.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/constant_acceleration.rs`

## Independent verification
**Positive / boundary:** x0=0,v0=2 m/s,a=3 m/s²,t=4s =>v=14 m/s,x=32m; a=0 uniform motion; t=0 initial.

**Negative / degeneracy / adversarial:** negative time outside scope, wrong units, missing acceleration factor 1/2, forged position, no relativistic/nonconstant dynamics.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-035: [original dossier](../../research/16_APPLIED_MATHEMATICS.md) — units, financial mathematics and cash-flow verification
- ALG-076: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — applied mathematics — units, finance and mechanics
