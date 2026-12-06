# MAT-APP-0101 — Exact compound interest and fixed annuity present value

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem applied; implementation slice; priority 72; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-SER-0103. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned typed exact rational principal P, per-period interest i with i>−1, integer n=0..128; level end-of-period cash flow A. Return accumulation P(1+i)^n and annuity-immediate PV A∑_{k=1}^n (1+i)^−k. No investment advice, dates/day-count, IRR, mortality, floats or rounding.

## Mathematical and implementation specification
Bounded exponentiation or iterative recurrence; PV use exact finite sum or formula A(1−(1+i)^−n)/i when i≠0, branch i=0 =>An. Verify independent cash-flow summation and n=0. Use per-period rate explicitly, reject mismatched nominal/annual rate unless converted outside. Scalar budget.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/mathema/src/number.rs`
- `crates/kernel/src/polynomial.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/financial_math.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/exact_finance.rs`

## Independent verification
**Positive / boundary:** P=100,i=1/10,n=2=>121; A=110,i=1/10,n=2=>2100/11 (100+1000/11); i=0,A=5,n=3=>15.

**Negative / degeneracy / adversarial:** i≤−1 invalid, negative n, rate convention mismatch, forged annuity due timing, high n/bits. Exact values not financial recommendation.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-035: [original dossier](../../research/16_APPLIED_MATHEMATICS.md) — units, financial mathematics and cash-flow verification
- ALG-076: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — applied mathematics — units, finance and mechanics
