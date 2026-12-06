# MAT-VIS-0101 — Discontinuity-aware rational plotting data (explicit function)

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem visualization; implementation slice; priority 61; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-NUM-0001, MAT-NUM-0101. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned typed plotting data, rational univariate function with source exclusions, finite rational viewport, bounded grid≤256, all real excluded roots independently isolated with existing admitted root representations. No rendered UI, implicit curves, general analytic graph topology or exact shape claims.

## Mathematical and implementation specification
Partition viewport at certified denominator/excluded roots; sample exact rational points inside each connected domain component, never at or across holes. Use exact evaluation, output ordered segment identifiers and exclusion markers; if roots cannot be fully isolated, return explicit unknown segments rather than connect. Numeric display conversion only after exact data. Verify each sample admissible and segment separation.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/rational_function.rs`
- `crates/kernel/src/real_root_isolation.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/plot_data.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/rational_plot_segments.rs`

## Independent verification
**Positive / boundary:** 1/x over [−2,2] has two segments, no line across 0; (x²−1)/(x−1) retains open hole at1 even if value x+1.

**Negative / degeneracy / adversarial:** unknown root count, pole/hidden canceled hole, sample at forbidden point, forged continuity, viewport reversed, too many samples; no false graph coverage.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-010: [original dossier](../../research/06_EQUATION_SOLVING.md) — exact rational inequality sign charts
- ALG-014: [original dossier](../../research/08_CALCULUS.md) — rational limits and shifted standard limits
- ALG-042: [original dossier](../../research/20_GRAPHING_AND_VISUALIZATION.md) — discontinuity-aware explicit function plots
- ALG-079: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — certified graphing and geometry visualization
