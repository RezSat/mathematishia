# MAT-GEO-0901 — Exact simple polygon triangulation by verified ears

v1 | specification_drafted | geometry | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0701, MAT-GEO-0304. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-043.

## Mathematical contract and implementation algorithm
Input simple CCW rational polygon with distinct vertices, preprocess redundant collinear consecutive vertices only if point lies between neighbors and area unchanged. Ear candidate (prev,v,next) strictly positive orientation, diagonal prev-next lies within polygon and no nonincident edge intersections; no other polygon vertex inside or on candidate triangle except adjacent endpoints (strict conservative ear test). Clip deterministic first ear, update polygon; ear theorem for simple polygons with collinear preprocessing reviewed. If no ear due degeneracy, unsupported not invented triangle. Verify each triangle vertices from polygon, positive orientation, interiors pairwise disjoint (exact segment/interior tests), boundary oriented edges cancel internally, total area equals polygon, n−2 triangles for preprocessed polygon. Replay each ear guarantees coverage. n≤128, O(n³) naive, exact bits. No self-intersecting polygons or holes.

## Derived acceptance keys and adversarial tests
unit square two triangles area1/2 each; concave arrow polygon valid ear sequence; triangle one ear output itself. Collinear polygon zero area invalid, bowtie invalid. Reject triangle outside concavity or overlapping, missing boundary edge.

## Source and proposed exclusive ownership
Orientation, segment intersections, simple polygon and area tasks.
- crates/kernel/src/polygon_triangulation.rs (proposed path)
- crates/kernel/tests/polygon_triangulation_mat_geo_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
