# MAT-ALG-0102 — Bounded equal-degree factor splitting after DDF

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem algebra; implementation slice; priority 79; complexity large; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-ALG-0101. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Odd admitted prime p, square-free monic product of irreducibles all degree d, verified DDF group. Degree ≤32. Deterministic candidate order bounded by context. Characteristic 2 separate research; no general LLL.

## Mathematical and implementation specification
For each bounded candidate a, first gcd(a,f), then gcd(a^((p^d-1)/2)-1,f) using exact exponent only if fits admitted bound. Nontrivial split recurses with product checks. Finish when degree d and independent is_irreducible succeeds. On no split/budget, return unresolved factor; do not claim completeness. Verify exact recomposition and all returned irreducibles.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/finite_field.rs`
- `crates/kernel/src/finite_field_factorization.rs`

### Exclusive proposed ownership
- `crates/kernel/src/finite_field_factorization.rs`
- `crates/kernel/tests/finite_field_edf.rs`

## Independent verification
**Positive / boundary:** F3: (x-1)(x+1)=x²-1 two linear factors; F5: (x²+2)(x²+3) two degree-two irreducibles, product x⁴+1 mod5.

**Negative / degeneracy / adversarial:** p=2, p^d exponent overflow, reducible alleged leaf, repeated factor, nontrivial split unavailable within budget, changed coefficient; preserve partial semantics.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-051: [original dossier](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md) — finite-field factorization beyond divisor enumeration
- ALG-052: [original dossier](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md) — complete modular rational factoring (Zassenhaus-style) and lattice alternative
