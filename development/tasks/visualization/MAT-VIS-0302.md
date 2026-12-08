# MAT-VIS-0302 — Implicit curves and inequality region cell certificates

v1 | specification_drafted | visualization | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0101, MAT-ALG-0203. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Polynomial F on rational rectangle, interval evaluate: excludes0 => no zero, strict sign classifies region; uncertain subdivide quadtree or retain boundary unknown. Edge intersections via univariate root certificate, no arbitrary connecting topology at saddle. Two curves possible intersections via both ranges, not exact sample equality. ≤16384 cells,depth16, explicit uncertainty.

## Independently derived public keys
x²+y²−1 on[2,3]² positive; near(1,0) uncertain; xy saddle not arbitrarily joined; F≤0 inside if upper≤0. Reject false empty when range contains0.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/implicit_plot.rs (proposed path)
- crates/kernel/tests/implicit_plot_mat_vis_0302.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-043: [implicit curves and inequality regions](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
