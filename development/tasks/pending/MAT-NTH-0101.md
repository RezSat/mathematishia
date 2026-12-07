# MAT-NTH-0101 — Exact generalized integer Chinese remainder theorem

**Specification v2 — drafted, review-gated; not implementation-ready.** Subsystem number_theory; implementation slice; priority 82; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-NTH-0201. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned integer-congruence module; two to 16 congruences with positive integer moduli and exact bounded Integer. No polynomial-modulus confusion or Diophantine nonlinear equations.

## Mathematical and implementation specification
Combine x≡a mod m and x≡b mod n. g=gcd(m,n), inconsistency iff g∤(b-a). Compute Bezout coefficients of m/g,n/g; t=((b-a)/g)*inverse(m/g mod n/g) mod n/g; result a+mt mod lcm(m,n). Normalize to [0,lcm). Repeat. Verify all congruences, lcm and inconsistency divisor witness. Terminate bounded count, check bit growth before products.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/mathema/src/number/integer.rs`
- `crates/kernel/src/context.rs`
- `crates/kernel/src/extended_gcd.rs`

### Exclusive proposed ownership
- `crates/kernel/src/integer_congruence.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/integer_congruence.rs`

## Independent verification
**Positive / boundary:** x≡2 mod6, x≡5 mod9 => x≡14 mod18; x≡2 mod3, x≡3 mod5 =>8 mod15; modulus1 adds no restriction.

**Negative / degeneracy / adversarial:** x≡0 mod2 and x≡1 mod4 inconsistent; zero/negative modulus invalid; huge bit growth refusal; forged representative or modulus reject.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec and verified prerequisites. Owner manages execution. 

## Primary research references
- ALG-033: [original dossier](../../research/15_ADVANCED_MATHEMATICS.md) — exact modular arithmetic and CRT
- ALG-077: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — integer equations, finite groups and graph algorithms

Use MAT-NTH-0201 checked integer Bézout, not polynomial extended_gcd. When reduced n/g=1, set t=0 directly; no modular inverse in zero ring. Verify inconsistency at the first conflicting pair and prove generalized period LCM by intersection of congruences.
