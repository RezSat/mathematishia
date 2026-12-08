# MAT-EDU-0302 — Verified alternative solution methods and selection

v1 | specification_drafted | education | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-EDU-0301. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
For quadratic Q[x], candidate rational factorization, completing square, formula. Require a≠0, certified factorability or discriminant conditions; each distinct typed derivation independently verifies same original solution set. Rank by documented verified step count, expression complexity and prerequisite tags, stable tie ID. No invented alternative or unverified trace; max3 methods,64 steps each, shared budget.

## Independently derived public keys
x²−5x+6 roots2,3 by factors and formula; irrational roots rational factor method not applicable; x²+1 real empty, complex only explicit. Reject correct answer with invalid trace.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/method_selection.rs (proposed path)
- crates/kernel/tests/method_selection_mat_edu_0302.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
