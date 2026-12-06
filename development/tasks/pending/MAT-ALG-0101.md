# MAT-ALG-0101 — Distinct-degree finite-field factorization certificate

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem algebra; implementation slice; priority 84; complexity large; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-ALG-0002. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Square-free monic f over existing admitted prime field, degree ≤32; use existing finite field polynomial operations. Return groups with all irreducible factors of common degree, not an irreducible factorization. Review existing limits before narrowing.

## Mathematical and implementation specification
Initialize h=x mod f, rem=f, d=1. Update h=h^p mod rem via bounded pow_mod; g=gcd(rem,h-x). Emit nonunit group for d; divide rem exactly, reduce h modulo rem, increment d; if 2d>deg rem remaining nonunit is one irreducible (prove using preceding eliminated degrees). Verify monic disjoint product, gcd tests for each prime divisor of d and x^(p^d)-x divisibility. Respect existing work/degree cap; partial groups retain unresolved rem.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/finite_field.rs`
- `crates/kernel/src/finite_field_factorization.rs`

### Exclusive proposed ownership
- `crates/kernel/src/finite_field_factorization.rs`
- `crates/kernel/tests/finite_field_ddf.rs`

## Independent verification
**Positive / boundary:** Over F2 f=(x+1)(x²+x+1)=x³+1 gives degree-1 and degree-2 groups. Over F3 (x-1)(x²+1) groups 1,2. Check coefficient product mod p.

**Negative / degeneracy / adversarial:** Composite modulus, non-square-free input, missing group, wrong degree label, exhausted iterations, 0/constant. Never label group irreducible when degree multiple of d.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-006: [original dossier](../../research/05_SYMBOLIC_ALGEBRA.md) — square-free and modular factorization
- ALG-051: [original dossier](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md) — finite-field factorization beyond divisor enumeration
