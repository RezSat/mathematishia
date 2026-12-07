# MAT-ADV-0101 — Review exact residue at a rational simple pole

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem advanced; implementation slice; priority 58; complexity expert; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Draft narrow rational meromorphic function N(z)/D(z) with rational real coefficient polynomial and rational simple pole r, D(r)=0,D′(r)≠0. Residue only, no general contour integration, complex branch or higher pole.

## Mathematical and implementation specification
Residue equals N(r)/D′(r) from Taylor expansion and simple-zero theorem; if N(r)=0 residue0 removable point, distinguish original undefined expression from analytic continuation. Verify D(r)=0,D′ nonzero and exact coefficient. No assumption of physical real-domain restriction in complex meromorphic context; explicit separate source guard.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/rational_function.rs`
- `crates/kernel/src/polynomial.rs`
- `crates/kernel/src/analytic_semantics.rs`

### Exclusive proposed ownership
- `crates/kernel/src/complex_analysis.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/simple_residue.rs`

## Independent verification
**Positive / boundary:** 1/(z−2) residue1; (2z+1)/(z²−1) at r=1 =>3/2, at r=−1=>1/2; z/z removable at0 residue0.

**Negative / degeneracy / adversarial:** D′(r)=0 higher pole unsupported; r not pole, zero D, forged coefficient, wrong field; no arbitrary contour or analytic branch conclusion.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-055: [original dossier](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md) — general real rational integration via exact partial fractions
- ALG-065: [original dossier](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md) — Laplace, Fourier and special-function algorithms with domains
- ALG-077: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — integer equations, finite groups and graph algorithms
