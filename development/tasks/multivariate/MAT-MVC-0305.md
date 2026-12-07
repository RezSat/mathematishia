# MAT-MVC-0305 — Polynomial vector calculus and line/surface integral certificates

v1 | specification_drafted | multivariate | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0301, MAT-MVC-0304. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
3D polynomial vector field: divergence sum ∂F_i/∂x_i, curl oriented cyclic minors. Line work over polynomial path r(t) rational endpoints: integrate F(r)·r' exactly. Flux through affine patch r(u,v) on rational rectangle: integrate F(r)·(r_u×r_v), orientation explicit; scalar surface area factor norm cross as exact radical. Verify chain, cross orientation, integration. Green on oriented rectangle compare boundary work and ∫(Q_x−P_y); Stokes on affine patch compare 4 edge integrals and curl flux; divergence on box compare six outward faces and ∫div. No arbitrary topology or singular fields. Degree<=8, ≤6 faces, checked expansion.

## Independently derived public acceptance keys
F=(−y,x,0) curl(0,0,2), unit square CCW work2, normal +z flux2; F=(x,y,z) divergence3, unit cube outward flux3; reverse orientation negates work. Reject wrong normal or omitted edge.

## Source and ownership
exact_matrix.rs vector operations and multivariate derivatives existing.
- crates/kernel/src/vector_calculus.rs (proposed new path)
- crates/kernel/tests/vector_calculus_mat_mvc_0305.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-018: [multivariate derivatives and stationary-point classification](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
