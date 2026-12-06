# MAT-ODE-0101 — First-order constant-coefficient linear ODE with polynomial forcing

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem ode; implementation slice; priority 68; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned typed ODE, y′+a y=p(x) with rational constant a, rational p degree≤16 and optional rational initial (x0,y0). Real whole line, no general nonlinear or variable coefficient ODE.

## Mathematical and implementation specification
If a≠0 find polynomial q by descending coefficients q_k=(p_k-(k+1)q_(k+1))/a. General solution q+C exp(−a(x−x0)); choose arbitrary x0=0 if no IVP, C=y0−q(x0) for IVP. If a=0 integrate p exactly and add constant. Verify q′+a q=p, homogeneous derivative rule, IVP value, completeness via uniqueness of homogeneous solution (integrating factor). Keep typed exponential or stop if representation absent.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/polynomial.rs`
- `crates/kernel/src/elementary_integration.rs`
- `crates/kernel/src/context.rs`

### Exclusive proposed ownership
- `crates/kernel/src/linear_ode.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/linear_ode_polynomial.rs`

## Independent verification
**Positive / boundary:** y′+2y=4x: q=2x−1, y=q+C e^(−2x); y(0)=3 =>C=4. y′=3x²=>x³+C.

**Negative / degeneracy / adversarial:** Wrong sign exponent, missing arbitrary constant, wrong IVP, unsupported nonlinear/variable coefficient, oversized bits. No numerical convergence claim.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-024: [original dossier](../../research/11_DIFFERENTIAL_EQUATIONS.md) — separable and first-order linear ODEs
- ALG-025: [original dossier](../../research/11_DIFFERENTIAL_EQUATIONS.md) — constant-coefficient linear ODE and numerical IVP
- ALG-073: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — differential equations — symbolic classifications and verified solutions
