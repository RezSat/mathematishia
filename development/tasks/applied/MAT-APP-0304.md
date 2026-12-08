# MAT-APP-0304 — Structured mathematical word-problem models

v1 | specification_drafted | applied | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-APP-0102. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Typed templates rate×time, mixture weighted total, interest and constant acceleration. Declare unknown, known exact data, units and constraints; construct equation with datum provenance, solve checked linear/quadratic and filter physical nonnegative constraints. Distinguish underdetermined/inconsistent/ambiguous, never infer missing units or arbitrary prose. ≤16 fields,4 equations; no LLM solver.

## Independently derived public keys
60km/h×2h=120km; 2L10%+3L20%=16%; missing rate underdetermined; negative physical time rejected; annual/monthly mismatch invalid.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/word_problem.rs (proposed path)
- crates/kernel/tests/word_problem_mat_app_0304.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
