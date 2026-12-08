# MAT-GEO-0702 — Exact polygon clipping and convex intersection

v1 | specification_drafted | geometry | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0701. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
For convex CCW rational subject polygon and convex CCW clip polygon verified, intersect sequential halfplanes of clip edges (Sutherland–Hodgman). For each subject segment p→q, signed s(p)=cross(edge,p−a), keep inside s>=0; if crossing, t=s(p)/(s(p)−s(q)) in[0,1], point p+t(q−p) exact. Cases in→in q; in→out intersection; out→in intersection then q; out→out none. Dedup adjacent equal points, remove collinear redundant vertices; degeneracy segment/point/empty explicit, handle coincident edge without dividing0. Certificate each step's output and halfplane membership, proof edges intersect exactly via linearity, convexity maintained. n,m<=64, output cap128, exact bounds. No general nonconvex clipping.

## Derived acceptance keys and adversarial tests
unit square intersect [1/2,3/2]×[0,1] rectangle area1/2; touching squares x=1 segment; disjoint empty; identical same square. Reject division on parallel coincident edge, negative orientation clip, lost degenerate intersection.

## Source and ownership
Hull and exact area; future plot region data reuses clipping.
- crates/kernel/src/convex_clip.rs (proposed path)
- crates/kernel/tests/convex_clip_mat_geo_0702.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
