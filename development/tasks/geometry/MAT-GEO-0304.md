# MAT-GEO-0304 — Exact polygon area, tetrahedron volume and affine transformations

v1 | specification_drafted | geometry | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0103. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Simple polygon rational vertices cyclic, validate nonadjacent segment intersection absence and distinct adjacent endpoints (collinear allowed if no overlap). Signed shoelace area 1/2 Σ cross(p_i,p_(i+1)); absolute area, orientation sign; self-intersecting unsupported not absolute algebraic area. Tetra volume |det(b−a,c−a,d−a)|/6, zero coplanar. Affine map x→Ax+b, area/volume scales |det A|, orientation sign, singular collapse; verify exact determinant and coordinate substitution. n≤128 vertices, O(n²) intersection checks.

## Independently derived public acceptance keys
unit square area1; reverse orientation signed−1; bowtie invalid; tetra origin/e1/e2/e3 volume1/6; scale diag(2,3) area6. Reject duplicate edge and sign loss.

## Source and ownership
segment predicates MAT-GEO-0103, ExactMatrix.
- crates/kernel/src/geometry_measure.rs (proposed new path)
- crates/kernel/tests/geometry_measure_mat_geo_0304.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
