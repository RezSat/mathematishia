# MAT-MVC-0303 — Quadratic constrained optimization on an affine subspace

v1 | specification_drafted | multivariate | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0102. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Min/max quadratic f=1/2 x^T Hx+c^Tx+k with symmetric rational H, linear constraint Ax=b. Solve feasibility using ExactMatrix; param x=x0+Nz; reduced quadratic H_r=N^THN. For strictly positive definite H_r (certified exact Sylvester leading minors) solve H_r z=−N^T(Hx0+c) unique global min; negative definite analogous max. Zero-dimensional feasible singleton both. Otherwise return critical candidate or unsupported; no global claim on semidefinite/indefinite. Verify constraints, stationarity and definiteness, derive Lagrange multiplier if consistent via A^Tλ=−grad. n<=8. No nonlinear constraints.

## Independently derived public acceptance keys
min x²+y² s.t. x+y=2 at(1,1), value2; infeasible x=1,x=2; x²−y² with no constraint saddle not global min. Reject rank-deficient constraint failure falsely infeasible.

## Source and ownership
exact_matrix.rs, multivariate_derivation.rs.
- crates/kernel/src/lagrange_affine.rs (proposed new path)
- crates/kernel/tests/lagrange_affine_mat_mvc_0303.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
