# MAT-IO-0303 — Canonical structured output, LaTeX and MathML

v1 | specification_drafted | input_output | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0201. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Checked visitor with precedence/parentheses, exact fractions; versioned JSON tagged union, exact number strings, domain/status/guards/accuracy explicit. MathML presentation subset mrow,mfrac,msup,msqrt,mi,mn,mo with XML escaping; no raw untrusted markup. LaTeX symbol escaping; accessible linear text including uncertainty. Supported subset roundtrip semantic, not display proof. Nodes4096,output256KiB.

## Independently derived public keys
(x+1)^2 parentheses,1/3 exact, [0,∞) infinity open, malicious symbol escaped/refused, partial explicit. Reject unknown version/duplicate JSON fields.

## Source and proposed ownership
problem_result/wire.rs and wire/solution.rs, derivation_render.rs.
- crates/kernel/src/problem_result/wire/rendering.rs (proposed path)
- crates/kernel/src/problem_result/wire.rs (existing at pinned tree)
- crates/kernel/tests/structured_rendering.rs (proposed path)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-041: [exact output and wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
