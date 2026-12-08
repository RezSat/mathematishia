# MAT-IO-0301 — Opt-in notation parser for systems, matrices and sets

v1 | specification_drafted | input_output | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0201. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Explicit system{eq;eq}, matrix[[a,b];[c,d]], set{a,b}, interval(a,b] separate entry context. Unicode minus × ÷ ≤ ≥ π token mapping retains UTF-8 source spans. Implicit multiplication only admitted adjacency, never split identifiers; document 1/2x precedence or refuse ambiguity. Validate rectangular matrices and exact set duplicates. 32768 bytes,4096 tokens,256 depth,dimension16. Preserve legacy grammar.

## Independently derived public keys
matrix[[1,2];[3,4]] shape2x2; ragged invalid; system{x+y=1;x−y=0}; interval(0,1] closure; ambiguous sin x policy explicit.

## Source and proposed ownership
frontend/src/lib.rs and natural.rs.
- crates/frontend/src/structured_notation.rs (proposed path)
- crates/frontend/src/lib.rs (existing at pinned tree)
- crates/frontend/tests/structured_notation.rs (proposed path)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-040: [bounded parsing and semantic lowering](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-041: [exact output and wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
