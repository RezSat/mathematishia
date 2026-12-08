# MAT-GEO-0303 — Conic classification through exact quadratic invariants

v1 | specification_drafted | geometry | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0302. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
For quadratic F(x,y)=Ax²+Bxy+Cy²+Dx+Ey+F0, symmetric Q=[[A,B/2],[B/2,C]]. If det Q≠0 translate center h=−Q^-1 l/2, constant k=F(h); diagonalize by real orthogonal eigenvectors (use exact algebraic witness or classify via trace/det without constructing axes). Positive/negative definite with sign k opposite => ellipse (circle iff Q scalar), k=0 point, same sign empty; indefinite k≠0 hyperbola, k=0 crossing lines. Rank1: along null direction linear coefficient nonzero parabola; else parallel lines/double line/empty by univariate discriminant. Rank0 affine line/all/empty. Verify translation, rank and signs, no floating discriminant only. General rotation coordinates research if algebraic basis unresolved.

## Independently derived public acceptance keys
x²+y²−1 circle; x²+y²+1 empty; x²−y²=0 crossing lines; x²−y parabola; x²−1 two lines; xy=1 hyperbola. Reject degenerate conic mislabeled by B²−4AC alone.

## Source and ownership
exact_matrix.rs and quadratic algebraic representation.
- crates/kernel/src/conics.rs (proposed new path)
- crates/kernel/tests/conics_mat_geo_0303.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
