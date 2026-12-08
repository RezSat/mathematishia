# MAT-GEO-0902 — Exact oriented closed polyhedron volume from triangular faces

v1 | specification_drafted | geometry | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0304, MAT-GEO-0302. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-044.

## Mathematical contract and implementation algorithm
Input rational 3D vertices and oriented triangular face index list representing convex polyhedron initially. Validate nondegenerate triangles (cross nonzero), each undirected edge exactly twice opposite directed, connected face adjacency. Require supplied strict interior rational point o with each oriented face normal n=(b−a)×(c−a) satisfying n·(o−a)<0 and every vertex n·(v−a)≤0 (outward supporting planes); ensure no duplicate/coplanar overlapping face triangulation (project to dominant coordinate plane and exact polygon overlap check; reject non-manifold). Under convex closed oriented boundary theorem, signed volume Σ det(a−o,b−o,c−o)/6, all positive per outward orientation, verify exact sum and no omitted faces via edge/convex coverage. Surface area Σ sqrt(||cross||²)/2 exact algebraic/symbolic. General nonconvex mesh or self-intersections unsupported; theorem review closed surface adequacy. V≤128,faces≤256, exact bit/work cap.

## Derived acceptance keys and adversarial tests
tetra vertices0,e1,e2,e3 volume1/6, interior(1/4,1/4,1/4); cube triangulated12 faces volume1. Reverse all faces rejected outward test (or explicit orientation diagnostic). Missing face edge incidence invalid. Reject flat polyhedron, duplicate overlapping triangles.

## Source and proposed exclusive ownership
Exact vector cross, tetra volume and convex hull geometry.
- crates/kernel/src/polyhedron_volume.rs (proposed path)
- crates/kernel/tests/polyhedron_volume_mat_geo_0902.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
