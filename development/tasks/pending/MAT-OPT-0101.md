# MAT-OPT-0101 — Independent exact LP primal-dual optimality verifier

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem optimization; implementation slice; priority 65; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned verifier only: maximize cᵀx subject Ax≤b,x≥0, rational m,n≤16. Given primal x and dual y≥0, check Aᵀy≥c, equal objectives. No simplex solver, no general unbounded/infeasible certificate yet.

## Mathematical and implementation specification
Validate dimensions; compute exact inequalities and objectives. If both feasible and cᵀx=bᵀy, weak duality establishes optimality. Reject if not equal, even if small gap. Verify resource limits. Optional complementary slackness derived as diagnostic, not substitute.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/exact_matrix.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/linear_optimization.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/lp_optimality_certificate.rs`

## Independent verification
**Positive / boundary:** max 3x+2y, x+y≤4,x≤2,y≤3; x=(2,2) obj10; dual (2,1,0) obj10 and feasible. Check equal objectives exactly.

**Negative / degeneracy / adversarial:** infeasible primal/dual, negative multiplier, gap, forged optimum, nonsensical dimensions, no infeasibility claim from failed verification.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-036: [original dossier](../../research/16_APPLIED_MATHEMATICS.md) — linear programming contract
- ALG-071: [original dossier](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md) — exact linear programming and convex optimization certificates
