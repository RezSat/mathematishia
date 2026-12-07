# MAT-IO-0302 — Safe bounded LaTeX input subset

v1 | specification_drafted | input_output | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-IO-0301. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Allowlist frac, sqrt, superscript braces, left/right delimiters, sin/cos/log/pi and comparisons; tokenize and lower to typed syntax before normalization, preserve spans/guards. No macro execution, file commands, unknown commands or ambiguous adjacency. Depth128,tokens4096,nodes4096; reject unmatched braces. Existing semantic lowering reused.

## Independently derived public keys
\frac{x^2-1}{x-1} retains x≠1; \sqrt{x^2} real principal; \input{...} rejected; unmatched brace source offset. Round-trip supported canonical form.

## Source and proposed ownership
frontend grammar and domain-aware lowering.
- crates/frontend/src/latex.rs (proposed path)
- crates/frontend/src/lib.rs (existing at pinned tree)
- crates/frontend/tests/latex_input.rs (proposed path)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-040: [bounded parsing and semantic lowering](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
