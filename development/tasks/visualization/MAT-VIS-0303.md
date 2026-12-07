# MAT-VIS-0303 — Structured 3D surfaces and vector-field samples

v1 | specification_drafted | visualization | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0301, MAT-NUM-0101. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Explicit polynomial/rational z=f(x,y) finite rectangle, adaptive cell range and optional gradient; mark uncertain/undefined near denominator, no mesh across unproved domain. Polynomial vector field exact grid vectors, norm², normalize only nonzero, arrow scaling presentation metadata. Structured zoom/resample requests, no GUI. ≤8192 cells, output cap.

## Independently derived public keys
z=x²+y² at(1,2)=5; F=(−y,x) at(1,0)=(0,1), origin zero; z=1/x split zero. Reject hidden uncertainty.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/surface_data.rs (proposed path)
- crates/kernel/tests/surface_data_mat_vis_0303.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-042: [discontinuity-aware explicit function plots](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-043: [implicit curves and inequality regions](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
