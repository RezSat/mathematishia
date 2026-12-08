# MAT-VIS-0304 — Exact plot landmarks and discontinuity annotations

v1 | specification_drafted | visualization | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0301, MAT-CAL-0305, MAT-SOL-0301. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
For rational plot classify source holes by limit, true vertical asymptote by one-sided infinity, horizontal/slant by division; intersections via guarded difference root solve, extrema via derivative certificate. Return exact witness/coordinate or one-sided status bound to equation; not inferred from samples. Degree≤8, roots≤32, shared budget.

## Independently derived public keys
(x²−1)/(x−1) hole(1,2), no vertical asymptote; 1/x vertical0; x² and1 intersect±1; x² min(0,0). Reject filled hole.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/plot_landmarks.rs (proposed path)
- crates/kernel/tests/plot_landmarks_mat_vis_0304.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-042: [discontinuity-aware explicit function plots](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
