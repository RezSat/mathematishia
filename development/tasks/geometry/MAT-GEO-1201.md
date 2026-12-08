# MAT-GEO-1201 — Exact bounded Voronoi cells via half-plane clipping

v1 | specification_drafted | geometry | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0702, MAT-GEO-0701. Owner assigns execution. Extended scope X-124.

## Mathematical contract and implementation algorithm
For distinct rational sites p_i in rational convex clipping polygon B, cell_i={x∈B:||x−p_i||²≤||x−p_j||² all j}. Expand to linear halfplane 2(p_j−p_i)·x≤||p_j||²−||p_i||²; clip B sequentially exact using convex clipping, retain degenerate point/segment/empty. Verify each polygon halfplane and step coverage; every x has nearest site, union covers B, interiors disjoint except ties on bisectors. Duplicate sites explicit grouped IDs (same cell, no fake distinct partition). Return clipped cells, adjacency only verified shared segment/point; no unbounded rays until separate representation. Cap sites≤64, vertices≤128 per cell, exact work.

## Derived acceptance keys and adversarial cases
sites(0,0),(2,0), B=[0,2]×[0,1]: split x=1, areas1 each. One site all B. Reject lost tie boundary or distance comparison via float.

## Public operation
geometry.voronoi_clipped (Q): sites:[Vec],clip_polygon:[Vec] -> cells,shared_boundaries,halfplane_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/voronoi_cells.rs (proposed)
- crates/kernel/tests/voronoi_cells_geo_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
