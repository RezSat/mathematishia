# MAT-GEO-0501 — Exact rational geometric reflection and rotation maps

v1 | specification_drafted | geometry | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0302, MAT-GEO-0305. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Reflection across line n·x=d in Q², n≠0: x'=x−2(n·x−d)n/(n·n). Verify midpoint on line and difference parallel n, reflection involution. Rotation with rational cos c and sin s satisfying c²+s²=1, about center h: h+[[c,−s],[s,c]](x−h); determinant1 and distance preservation. General exact angle sin/cos symbolic only if reviewed special-angle witness. Composition affine exact, orientation explicit. n≤3 for plane reflection, bounded points≤128.

## Coordinator-derived public acceptance keys
reflect(2,3) across x=1 ->(0,3); rotate(1,0) 90° ->(0,1); c=3/5,s=4/5 preserves norm; reject c²+s²≠1 and zero normal.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/geometry_transform.rs (proposed path)
- crates/kernel/tests/geometry_transform_mat_geo_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
