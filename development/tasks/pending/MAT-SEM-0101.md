# MAT-SEM-0101 — Expose native bounded radical extraction through checked public routes

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem semantics; implementation slice; priority 93; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Reuse existing RadicalOperation, DomainPreconditionReport::simplify_radical and verify_radical_simplification. Add one opt-in typed real square-factor/quotient route only if source audit confirms absent. Preserve all operand guards, native 1,000,000 nonsquare bound, exact square fast path and legacy grammar. No new radical solver.

## Mathematical and implementation specification
Parse separately guarded operands; call existing checked kernel operation, independently verify against original bound operands before encoding exact rational scale and square-free radicand. Preserve nonnegative numerator branch, strictly positive quotient denominator, conditional/refused status, and original requirements. CLI and Python use same request and wire code; no floating conversion.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/analytic_semantics.rs`
- `crates/kernel/src/problem_result/wire/school.rs`
- `crates/frontend/src/school.rs`
- `crates/cli/src/lib.rs`
- `crates/python/src/lib.rs`

### Exclusive proposed ownership
- `crates/kernel/src/problem_result/wire/school.rs`
- `crates/frontend/src/school.rs`
- `crates/cli/src/lib.rs`
- `crates/python/src/lib.rs`
- `crates/kernel/tests/radical_public_routes.rs`

## Independent verification
**Positive / boundary:** sqrt(8)=2 sqrt(2); sqrt(18)/sqrt(2)=3; sqrt(0)=0; sqrt(1/8)=sqrt(2)/4. Squared identity plus nonnegative branch; compare CLI/Python exact fields.

**Negative / degeneracy / adversarial:** Negative real radicand, quotient denominator 0, out-of-bound nonsquare, forged negative scale or omitted guard; reject unsupported symbolic/nested radicand. No legacy grammar change.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-003: [original dossier](../../research/04_MATHEMATICAL_FOUNDATIONS.md) — exact principal square roots and radicals
- ALG-044: [original dossier](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md) — partial-function semantics and checked domain preservation
- ALG-047: [original dossier](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md) — exact scalar efficiency and safe root extraction
- ALG-041: [original dossier](../../research/19_INPUT_OUTPUT_SYSTEMS.md) — exact output and wire contracts
- ALG-078: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — robust parsing, typed wire and mathematical image input
