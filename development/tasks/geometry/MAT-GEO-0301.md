# MAT-GEO-0301 — Exact triangle side validation and algebraic area

v1 | specification_drafted | geometry | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0202. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
SSS rational positive sides a,b,c strict triangle inequalities; semiperimeter s, area sqrt(s(s−a)(s−b)(s−c)) as nonnegative exact radical/witness; angle opposite a via cos A=(b²+c²−a²)/(2bc) in (−1,1), exact inverse angle representation only after MAT-TRI-0101. Verify all inequalities, squared area, cos values, not numeric angle. Degenerate collinear separate invalid triangle. SAS/ASA/SSA require inverse-angle range and branch enumeration separate task; no SSA ambiguity guessed.

## Independently derived public acceptance keys
3,4,5 area6 and cos opposite5=0; equilateral2 area sqrt3; 1,1,2 degenerate; 1,2,4 invalid. Reject negative sides, swapped angle label, forged area sign.

## Source and ownership
exact_matrix.rs rational vector tools; geometry module proposed.
- crates/kernel/src/triangles.rs (proposed new path)
- crates/kernel/tests/triangles_mat_geo_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
