# MAT-IO-0304 — Constrained prose and mathematical image adapter design

v1 | research_required | input_output | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-APP-0304, MAT-IO-0301. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Specify template extraction and external OCR token-box adapter, not OCR engine or production LLM solver. Candidate typed request with spans/confidence, alternative ASTs, explicit confirmation when ambiguous. Validate grammar, units, token bounding boxes and size; privacy and no executable content. Corpus handwritten 1/l, fraction/minus, exponent location; exact normalized AST accuracy and abstention separately. Deliver schema and concrete template slices.

## Independently derived public keys
'20 percent of 80'→PercentOf(20,80); x2 ambiguous; minus/fraction uncertain, do not guess; malformed box rejected. OCR confidence not mathematical proof.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- development/architecture/MAT-IO-0304.md (proposed path)
Deliver reviewed theorem, exact representations, conditions, proof/counterexamples, resource and termination policy and concrete follow-on implementation slices. No production implementation or mathematical completion claim.

## Public integration and acceptance
Specify future Rust/CLI/Python contract and limitations. Independent mathematical review required.

## Research
- ALG-040: [bounded parsing and semantic lowering](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
