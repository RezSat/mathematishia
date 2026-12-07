# MAT-EDU-0303 — Reproducible problem sets, difficulty and worksheet data

v1 | specification_drafted | education | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-EDU-0102, MAT-EDU-0302. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Versioned seeded generator linear/quadratic with rational roots and percent tasks. Generate from known solution, validate independently, reject duplicates and degenerate leading term; difficulty structural rubric (steps, denominator bits, signs, method), not empirical claim. Return ordered typed problems, separate answer key, seed/version, optional verified trace, printable data not UI. ≤100 items,1000 attempts, deterministic failure.

## Independently derived public keys
Same seed/version same IDs; roots2,3 -> x²−5x+6; reject answer leak, nonunique generated problem or invented difficulty score.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/practice_sets.rs (proposed path)
- crates/kernel/tests/practice_sets_mat_edu_0303.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
