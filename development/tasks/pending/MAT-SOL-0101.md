# MAT-SOL-0101 — Review certified general algebraic inequality endpoints

**Specification v2 — drafted, review-gated; not implementation-ready.** Subsystem equations; implementation slice; priority 74; complexity expert; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-ALG-0201, MAT-ALG-0202, MAT-ALG-0203. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Draft extension from existing ExactQuadraticRoot critical points to a reviewed exact real algebraic endpoint type. Admit univariate Q rational inequalities, all numerator/denominator/exclusion roots certified. No implementation until ordering/equality of arbitrary algebraic roots approved.

## Mathematical and implementation specification
Isolate all distinct real roots with multiplicities and exact disjoint order; include excluded zeros of original source. For each open interval choose exact rational test point between isolating bounds, determine sign by exact evaluation; endpoints admitted iff original defined and relation nonstrict/zero. Verify root completeness via Sturm counts, ordering, sign samples, endpoint exclusions and interval union. Preserve degenerate zero numerator. Stop if any root or order unresolved.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/inequalities.rs`
- `crates/kernel/src/real_root_isolation.rs`
- `crates/kernel/src/sturm_count.rs`
- `crates/kernel/src/polynomial_solution_set.rs`

### Exclusive proposed ownership
- `crates/kernel/src/inequalities.rs`
- `crates/kernel/tests/algebraic_inequality_endpoints.rs`

## Independent verification
**Positive / boundary:** x³−2≥0 ⇒ [real cube root2,∞); (x³−2)/(x−1)>0 has solution (−∞,1) ∪ (real cube root 2,∞); both endpoints excluded.

**Negative / degeneracy / adversarial:** omitted root, overlapping intervals, root/pole common factor canceled but excluded, even multiplicity, forged order, incomplete isolate; no numeric endpoint equality.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until independent mathematical review and verified prerequisites. Owner manages execution. 

## Primary research references
- ALG-007: [original dossier](../../research/06_EQUATION_SOLVING.md) — Sturm root isolation and multiplicities
- ALG-010: [original dossier](../../research/06_EQUATION_SOLVING.md) — exact rational inequality sign charts
- ALG-048: [original dossier](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md) — canonical real algebraic numbers and order
- ALG-053: [original dossier](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md) — semialgebraic equations, inequalities and cylindrical algebraic decomposition

Use MAT-ALG-0201 for all polynomial roots including repeated factors, MAT-ALG-0202 for order/equality and MAT-ALG-0203 for exact endpoint signs. Treat source exclusions separately from simplified denominator. For a zero numerator, whole defined domain satisfies =, <=, >=; none satisfies !=, <, >. At each critical singleton admit iff every original guard holds and exact sign satisfies relation. Use sorted union of certified roots and independently verify every cell and endpoint; refuse on any unresolved order or sign. No new root solver. Owner scope: [override](../../contracts/task-library-owner-scope.md).
