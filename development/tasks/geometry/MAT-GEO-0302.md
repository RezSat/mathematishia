# MAT-GEO-0302 — Exact affine 3D lines, planes and circle intersections

v1 | specification_drafted | geometry | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0102, MAT-ALG-0202. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Plane n·x=d with n nonzero Q³; line p+tv, v nonzero. n·v≠0 -> t=(d−n·p)/(n·v); zero numerator/denominator classify contained vs parallel disjoint. Point-plane squared distance (n·p−d)^2/(n·n), exact sqrt optional. Circle center c, radius²>0; intersect affine 2D line by quadratic ||p+tv−c||²=r², solve exact real roots, verify coordinates and count. Plane-plane intersection via exact linear system; no arbitrary algebraic input coordinates. Bound dims3, degree2.

## Independently derived public acceptance keys
z=0,line (0,0,1)+t(1,0,−1) ->(1,0,0); parallel contained classification; unit circle y=0 ->±(1,0), y=1 tangent, y=2 empty; distance origin to z=2 is2.

## Source and ownership
ExactVector and ExactMatrix; MAT-GEO-0102 line intersection.
- crates/kernel/src/coordinate_geometry.rs (proposed new path)
- crates/kernel/tests/coordinate_geometry_mat_geo_0302.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
