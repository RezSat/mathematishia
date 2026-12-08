# MAT-VER-0302 — Cumulative mathematical resource and adversarial-input audit

v1 | research_required | verification | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Audit EvaluationContext/WorkBudget and public decode/dispatch, check cumulative budget across parser/solver/verifier/rendering, preflight bits, degree, terms, recursion, shape, certificate/output sizes. Locate reset bypasses only with reproducible witness; design shared budget threading; bounded fuzz seeds, no unbounded allocation/panic. Separate deterministic work vs host isolation (owner). Deliver exact source map, concrete patch slices and benchmark.

## Independently derived public keys
4097-node cap refusal if configured, enormous exponent refused before allocation, nested calls cannot reset cumulative work, malformed proof over cap; no vulnerability claim absent witness.

## Source and proposed ownership
context.rs,budget.rs,frontend limits,wire.
- development/architecture/MAT-VER-0302.md (proposed path)
Deliver reviewed theorem, exact representations, conditions, proof/counterexamples, resource and termination policy and concrete follow-on implementation slices. No production implementation or mathematical completion claim.

## Public integration and acceptance
Specify future Rust/CLI/Python contract and limitations. Independent mathematical review required.

## Research
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-040: [bounded parsing and semantic lowering](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
