# MAT-IO-0101 — Opt-in exact scientific notation lexical admission

**Specification v1 — drafted, review-gated; not implementation-ready.** Subsystem input_output; implementation slice; priority 73; complexity medium; risk high. Required capability: Rust and local-shell trusted test host. Coordination issue #185. Pinned source baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; recheck actual main before admission. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-ALG-0001. Reverse dependencies derived from registry. Shared paths require exclusive ownership; no simultaneous conflicting edits.

## Objective, supported domain and exclusions
Existing legacy ParseErrorKind::UnsupportedScientificNotation is explicit. Add new opt-in syntax only after frontend/version review; exact decimal mantissa followed by e/E and signed integer exponent with unambiguous token boundaries, abs exponent≤256, mantissa≤256 digits. No implicit reinterpretation of symbol e, arbitrary scientific units, or legacy change.

## Mathematical and implementation specification
Lex whole number with exponent only in new admitted mode; parse mantissa to rational digits/10^k, multiply exact 10^exp (negative denominator), preflight bit/digit bounds. Reject malformed exponent and ambiguous adjacency under documented policy; preserve original source span and error byte offset. No floating.

Use current exact `Integer`/`Rational` and `EvaluationContext` where applicable, never a production CAS or LLM. No new dependency, arbitrary parser extension or public API without reviewed contract. New module paths below are *planned*, not asserted existing. Reconcile exact signatures and resource-limit APIs from audited source before marking ready. Preserve legacy behavior. Check mathematical preconditions before applying the theorem; invalid, undefined, unsupported and resource refusal remain distinct. Do not fabricate result completeness or teaching evidence. Any unresolved theorem/representation remains blocked.

### Existing paths to inspect (or explicitly planned prerequisite)
- `crates/frontend/src/lib.rs`
- `crates/frontend/src/natural.rs`
- `crates/cli/PARITY.md`

### Exclusive proposed ownership
- `crates/frontend/src/natural.rs`
- `crates/frontend/tests/scientific_notation.rs`

## Independent verification
**Positive / boundary:** 1.25e-3=1/800; 2E3=2000; −3.0e+2=−300. Legacy mode retains unsupported behavior, symbol e independent.

**Negative / degeneracy / adversarial:** 1e,1e+,1e99999, ambiguous 2ex, exponent sign only, huge mantissa, Unicode byte offsets; no silent implicit multiplication.

Use exact independently computed keys, not engine-produced expected values. Test certificate forgery (alter one coefficient/guard/witness, drop a component, wrong domain, overbound input), budget refusal, deterministic repeated calls, and metamorphic transformations valid for the specific domain (e.g. rename variables, scale by nonzero scalar, reorder commutative inputs, exact recomposition). Cross-interface checks only for explicitly exposed operation. Never weaken protected acceptance fixtures. The verifier must check the original bound input, preconditions, exact algebra and completeness claimed, not just rerun strategy heuristics. Review resource limits and intermediate growth against actual source. Independent reviewer adds unseen family and records expected keys before worker implementation.

## Completion gate
Follow the [engineering contract](../../standards/ENGINEERING.md), [domain/result contract](../../contracts/domain-result.md), [representation contract](../../contracts/representations.md) and [independent acceptance](../../contracts/acceptance.md). All four local Rust commands, seven exact-head CI jobs, independent mathematical review, path validation, focused PR with task ID/base/limitations and post-merge verified integration required. Document bounded public surface and limitations only if exposed. No claim or completion until reviewed spec, prerequisites and safe dispatcher qualify. 

## Primary research references
- ALG-040: [original dossier](../../research/19_INPUT_OUTPUT_SYSTEMS.md) — bounded parsing and semantic lowering
- ALG-044: [original dossier](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md) — partial-function semantics and checked domain preservation
- ALG-078: [original dossier](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md) — robust parsing, typed wire and mathematical image input
