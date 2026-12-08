# MAT-GEO-0701 — Exact convex hull and certified point-in-polygon classification

v1 | specification_drafted | geometry | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0103, MAT-GEO-0304. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Rational 2D points n<=256; sort lex exact, deduplicate. Monotone chain lower/upper: while last two and candidate orientation≤0 pop (exclude intermediate collinear boundary points by policy); concatenate without duplicate endpoints, collinear all gives segment endpoints, one point singleton. Verify hull vertices subset input, CCW strict convexity for polygon, every input lies in all oriented edge halfplanes; then hull equals convex hull by containment both directions. For general simple rational polygon (validated by prior task), classify point: exact boundary segment check first, then horizontal ray to right using half-open y rule (y_i<=p_y<y_j or reverse), crossing x>p_x computed exact rational, parity odd inside. No self-intersecting polygon, no floating epsilon. Caps256, O(n log n) hull plus O(nh) verifier; point query O(n).

## Derived acceptance keys and adversarial tests
square+center hull four corners, collinear (0,0),(1,0),(2,0) hull segment endpoints; concave polygon point in notch outside, vertex boundary; triangle (0,0),(2,0),(0,2), (1/2,1/2) inside,(1,1) boundary,(2,2) outside. Reject hull missing extremal point, double counting vertex crossings.

## Source and ownership
Exact orientation and segment predicates; polygon area task.
- crates/kernel/src/convex_hull.rs (proposed path)
- crates/kernel/tests/convex_hull_mat_geo_0701.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
