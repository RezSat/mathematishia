# MAT-EDU-0102 — Deterministic bounded linear-equation practice generation

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem education; implementation slice; priority 60; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned typed seed and count≤32, construct one-variable exact integer linear equations ax+b=c with a nonzero and bounded coefficients, independently keyed chosen root r. Reproducibility, not difficulty classification or AI-generated answer.

## Mathematical and implementation specification
Use explicit versioned deterministic small PRNG or enumerator (no new dependency); choose bounded a,b,r, set c=ar+b. Store seed/version and independent key r, prove uniqueness a≠0 and substitution. Verify generated input using existing solver separately; do not derive key from solver. Preserve user domain, no denominator cases yet.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/solve_linear.rs`
- `crates/kernel/src/step_records.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/practice_generation.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/linear_practice.rs`

## Independent verification
**Positive / boundary:** a=3,b=2,r=−4 =>3x+2=−10, unique −4; same seed/version/count yields identical cases.

**Negative / degeneracy / adversarial:** a=0, out-of-range coefficients, duplicate within batch if uniqueness promised, forged key, unbounded seed/count. No claims of psychometric difficulty.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-009: [original dossier](../../research/06_EQUATION_SOLVING.md) — solution-set semantics and reversible algebra
- ALG-017: [original dossier](../../research/18_TEACHING_AND_PROOFS.md) — checked derivations
- ALG-080: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — independent teaching traces, hints and answer checking
