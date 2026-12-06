# MAT-DIS-0103 — Finite group Cayley-table validator

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem discrete; implementation slice; priority 62; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned finite operation table on n=1..32 explicitly numbered elements; classify group vs not with first deterministic counterexample. No arbitrary presented groups, isomorphism classification or ring theory.

## Mathematical and implementation specification
Validate n×n entries in range; search two-sided identity; for each element require two-sided inverse; check associativity for every triple (n³≤32768), using exact table lookups. Verify negative witness explicit invalid closure, missing identity/inverse (complete finite search) or triple inequality. Positive certificate contains identity/inverses and independent exhaustive association.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/finite_algebra.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/finite_group_validation.rs`

## Independent verification
**Positive / boundary:** Z/2 table [[0,1],[1,0]] group identity0; n=1 trivial; table [[0,0],[0,0]] no two-sided identity.

**Negative / degeneracy / adversarial:** ragged/out-of-range, n=0/33, Latin square not assumed associative, forged witness, no infinite algebra claim.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-077: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — integer equations, finite groups and graph algorithms
