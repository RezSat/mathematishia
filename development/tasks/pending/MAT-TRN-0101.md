# MAT-TRN-0101 — Bounded unilateral Laplace transform of polynomial times exponential

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem transforms; implementation slice; priority 67; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001, MAT-SER-0104. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
New planned typed real transform for p(t)e^(a t), rational a and p degree≤16, t≥0. Return rational function of s with real ROC s>a (for nonzero polynomial), separate zero polynomial all-real ROC. No bilateral transform, Fourier, inverse/general distributions.

## Mathematical and implementation specification
Integrate each monomial: ∫_0∞t^k exp(−(s−a)t)dt=k!/(s−a)^(k+1) for s>a, justified by repeated integration by parts and exponential dominates polynomial. Sum exact rational terms. Check highest nonzero degree gives divergence for s≤a unless p=0. Verify coefficient identity, ROC and exact factorials. Guard original source representation.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/kernel/src/polynomial.rs`
- `crates/kernel/src/elementary_integration.rs`

### Exclusive proposed ownership
- `crates/kernel/src/transforms.rs`
- `crates/kernel/src/lib.rs`
- `crates/kernel/tests/laplace_polynomial_exp.rs`

## Independent verification
**Positive / boundary:** L{t²e^(3t)}=2/(s−3)^3,s>3; L{1+t}=1/s+1/s²,s>0; zero function transform0 all real.

**Negative / degeneracy / adversarial:** s=a or s<a for nonzero p, nonrational parameter, unsupported exp products, forged ROC or missing factorial. No claim complex branch or distribution transform.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-022: [original dossier](../../research/10_SERIES_AND_TRANSFORMS.md) — transform contracts
- ALG-065: [original dossier](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md) — Laplace, Fourier and special-function algorithms with domains
