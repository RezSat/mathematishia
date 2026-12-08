# MAT-MVC-0501 — Polynomial directional derivatives and exact tangent plane/normal geometry

v1 | specification_drafted | multivariate | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0301. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
For differentiable polynomial F:Q^n→Q at rational point p, gradient g. Direction derivative in vector v =g·v; unit direction derivative (g·v)/sqrt(v·v) if v≠0, exact radical. Graph z=f(x,y): tangent z=f(p)+f_x(p)(x−p_x)+f_y(p)(y−p_y). Implicit F(x,y,z)=0 require F(p)=0 and ∇F(p)≠0, tangent ∇F(p)·(x−p)=0, normal line p+t∇F(p); no tangent claimed singular. Verify derivatives and point incidence; dim≤4, degree≤8.

## Coordinator-derived public acceptance keys
f=x²+y² at(1,2): z=5+2(x−1)+4(y−2); sphere x²+y²+z²=1 at(0,0,1) plane z=1; F=x²+y² at origin singular. Reject zero direction and off-surface point.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/tangent_geometry.rs (proposed path)
- crates/kernel/tests/tangent_geometry_mat_mvc_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-018: [multivariate derivatives and stationary-point classification](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
