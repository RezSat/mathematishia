# MAT-MUL-1001 — Exact polynomial integration over rational triangulated polygons

v1 | specification_drafted | multivariate | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0901. Owner manages implementation. Extended scope X-059.

## Mathematical contract and implementation algorithm
Validate simple polygon and certified triangulation. For triangle map x=a+u(b−a)+v(c−a), Δ u,v≥0,u+v≤1; expand P exactly, multiply by |det|. Moment ∫Δu^i v^j=i!j!/(i+j+2)! by integration in v and integer beta identity. Sum triangle integrals, certificate triangulation, substitutions, moment terms. Unsigned area by default; signed orientation separate. Cap64 triangles,degree12,terms512. Tetrahedral analog only supplied valid tetrahedralization, moment product factorial/(sum+3)!; not infer partition from surface.

## Derived acceptance keys and adversarial tests
Right unit triangle ∫1=1/2,∫x=1/6,∫xy=1/24; unit square ∫(x²+y²)=2/3. Reject overlapping triangles and signed determinant used unsigned.

## Proposed public route
multivariate.integrate_polygon (Q): polynomial:MVPoly,vertices:[Vec] -> value,triangulation_and_moment_certificate. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/polygon_integral.rs (proposed)
- crates/kernel/tests/polygon_integral_mul_1001.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
