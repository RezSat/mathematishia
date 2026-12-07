# MAT-MVC-0304 — Polynomial iterated integration and coordinate Jacobian

v1 | specification_drafted | multivariate | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0103, MAT-MVC-0301. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Extend exact polynomial rectangular integration to three dimensions and nested polynomial bounds (ordered variables, inner bounds depend only outer; verify order on admitted rational box/sign region). Termwise integrate x^k then substitute bounds exactly and repeat. Coordinate change affine map x=Ay+b, determinant nonzero, multiply |det A|; for polar/cylindrical/spherical specify conventions r≥0, θ range≤2π, φ colatitude∈[0,π], factors r,r,r² sinφ, avoid multiple coverage and axes measure-zero; evaluate separable polynomial/trig cases only, other charts require reviewed injectivity and integration. Keep curvilinear formula design gated for general domains. Degree<=8, terms<=512.

## Independently derived public acceptance keys
∫_[0,1]^3 xyz=1/8; ∫_0^1∫_0^x y dy dx=1/6; affine scaling diag(2,3) area6; unit disk ∫r dr dθ=π; unit ball volume4π/3. Reject reversed dependent bounds and missing Jacobian.

## Source and ownership
existing MAT-MVC-0103 rectangle task; multivariate polynomial and exact matrix reuse.
- crates/kernel/src/iterated_integrals.rs (proposed new path)
- crates/kernel/tests/iterated_integrals_mat_mvc_0304.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
