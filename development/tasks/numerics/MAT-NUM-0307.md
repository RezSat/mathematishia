# MAT-NUM-0307 — Certified one-dimensional convex minimization

v1 | specification_drafted | numerics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0305, MAT-CAL-0305. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Polynomial f on [a,b], prove f''≥c>0 exact interval or sign chart. If f'(a)≥0 min a, if f'(b)≤0 min b, otherwise unique derivative root bracket/refine. Return location and value enclosures, separate width targets; verify convexity, signs, existence. Flat case existing exact extrema, no multivariate claim. Degree≤16,128 refinements.

## Independently derived public keys
(x−2)^2 [0,3] min2 value0; x² [1,2] min1; −x² not convex; reject stationary point without convexity.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/convex_min.rs (proposed path)
- crates/kernel/tests/convex_min_mat_num_0307.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-061: [numerical root-finding with existence, uniqueness and completeness](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
