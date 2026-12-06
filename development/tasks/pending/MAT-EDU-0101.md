# MAT-EDU-0101 — Checked teaching trace for generalized rational simple-pole integration

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem education; implementation slice; priority 65; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-CAL-0101. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
After native multi-simple-pole certificate integrated, project a complete strategy-level trace only for verified input, factor, decomposition, and primitive; preserve existing two-pole/order-two teaching paths. No invented algebraic manipulations.

## Mathematical and implementation specification
Build typed claims: original guarded source; verified factor identity; exact quotient/remainder; each residue or complete recomposition; integrate polynomial/log terms; derivative identity and component constants. Verify record order, source binding, premises, all restrictions and exact domain; emit complete trace only if checker accepts. Display is derived, not proof.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/step_records.rs`
- `crates/kernel/src/problem_result/wire/school/teaching.rs`
- `crates/kernel/src/elementary_integration/partial_fractions.rs`

### Exclusive proposed ownership
- `crates/kernel/src/step_records.rs`
- `crates/kernel/src/problem_result/wire/school/teaching.rs`
- `crates/kernel/tests/multi_pole_teaching.rs`

## Independent verification
**Positive / boundary:** Use 1/[x(x−1)(x+1)] with residues −1,1/2,1/2; correct trace verifies and retains all holes. Cross-interface v2 consistent.

**Negative / degeneracy / adversarial:** mutate factor, residue, drop guard, reorder/delete records, source mismatch, unsupported factor marked complete, forged display. Reject without falling back to invented steps.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-017: [original dossier](../../research/18_TEACHING_AND_PROOFS.md) — checked derivations
- ALG-055: [original dossier](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md) — general real rational integration via exact partial fractions
- ALG-080: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — independent teaching traces, hints and answer checking
