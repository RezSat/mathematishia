# MAT-GEO-0305 — Typed geometric construction DAG and exact proof predicates

v1 | specification_drafted | geometry | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0302. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Typed DAG nodes free rational point, line through distinct points, circle(center,r²), line-line/line-circle intersection, midpoint. References only earlier IDs, multiple intersections explicit branch selection via deterministic lex algebraic coordinates, tangent single; invalid/degenerate construction status retained downstream. Prove incidence by exact substituted equations, perpendicular/parallel by dot/determinant, congruence squared distances. Return source IDs and dependency graph for interactive adapters, no GUI. For drag recompute descendants from changed free points; do not assert topology stable across discriminant zero. Cap128 nodes, degree/bit growth; initially rational line inputs and algebraic output terminal nodes.

## Independently derived public acceptance keys
midpoint (0,0),(2,2)=(1,1); perpendicular bisector proof squared distances; coincident points cannot define line; circle tangent returns one point. Reject cyclic references, wrong branch, forged incidence.

## Source and ownership
geometry tasks and existing vector kernels; frontend consumer excluded.
- crates/kernel/src/construction_dag.rs (proposed new path)
- crates/kernel/tests/construction_dag_mat_geo_0305.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
