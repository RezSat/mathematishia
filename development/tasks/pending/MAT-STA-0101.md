# MAT-STA-0101 — Exact bounded integer factorial and binomial coefficient

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem statistics; implementation slice; priority 78; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned exact integer n!, choose(n,k) with 0≤n≤256 and integer k; choose zero when k outside [0,n] under combinatorial convention, invalid n<0. No gamma generalization.

## Mathematical and implementation specification
Factorial bounded iterative multiply. For choose use k=min(k,n−k), update c←c(n−i+1)/i exact integer division i=1..k; verify divisibility and independent Pascal recurrence for small inputs. Check bit/resource budget before multiplication; use normalized exact Integer.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/mathema/src/number.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/discrete_probability.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/combinatorial_counts.rs`

## Independent verification
**Positive / boundary:** 0!=1; 5!=120; C(5,2)=10; C(0,0)=1; C(5,6)=0; symmetry C(10,3)=C(10,7)=120.

**Negative / degeneracy / adversarial:** negative n, noninteger, n>256, forged coefficient or nonexact division, scalar overflow. No floating factorial.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-031: [original dossier](../../research/14_PROBABILITY_STATISTICS.md) — discrete distributions and combinatorics
- ALG-033: [original dossier](../../research/15_ADVANCED_MATHEMATICS.md) — exact modular arithmetic and CRT
