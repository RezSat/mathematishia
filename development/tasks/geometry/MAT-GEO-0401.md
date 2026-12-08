# MAT-GEO-0401 — Exact circle-circle intersections and angle certificates

v1 | specification_drafted | geometry | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0302. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Circles centers rational c1,c2,r_i²>0. If centers equal classify coincident iff radius² equal else disjoint; else subtract squared equations to produce radical axis linear, intersect with first circle using existing line/circle quadratic method. Verify each candidate satisfies both, completeness by subtraction, tangent classification. Angle between rational nonzero vectors cosine = dot/(sqrt(norm² product)), signed orientation separately 2D cross; inverse angle exact expression or enclosure when reviewed. Cap degree2 and dims3; no arbitrary arc intersection.

## Independently derived public keys and adversarial cases
unit circles centers(0,0),(1,0) intersections (1/2,±sqrt3/2); centers(2,0) tangent(1,0); coincident infinite; orthogonal vectors angleπ/2. Reject zero vector angle, wrong radical axis.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/circle_intersections.rs (proposed path)
- crates/kernel/tests/circle_intersections_mat_geo_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
