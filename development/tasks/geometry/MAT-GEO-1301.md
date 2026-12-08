# MAT-GEO-1301 — Exact rigid and affine transformations with orientation and metric certificates

v1 | specification_drafted | geometry | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-GEO-0101, MAT-LIN-0301. Owner assigns execution. Extended scope X-154.

## Mathematical contract and implementation algorithm
Represent affine map x↦A x+b over Q, dimension2 or3, compose (A2A1,A2b1+b2), inverse if det A≠0 verified. Classify isometry iff A^T A=I, orientation-preserving iff det>0, reflection if isometry det−1 (general improper rotation not necessarily single mirror; label precisely). Uniform similarity iff A^T A=s²I,s²>0 exact, scale sqrt rational/algebraic. Transform lines/planes via point/direction, normals by A^-T (not A unless orthogonal), conic quadratic form Q' =H^-T Q H^-1 homogeneous augmented matrix. Verify incidence, distances/determinant scale, degeneracy if singular map; no inverse. Rational rotation representation via Pythagorean parameters or exact special-angle algebraic future. Caps dimension3, exact bit/work.

## Derived acceptance keys and adversarial cases
A=[[0,−1],[1,0]] rotation90 det1; diag(−1,1) reflection; diag(2,2) scale2 area4; diag(2,1) not similarity. Plane normal transform inverse transpose. Reject orientation inferred from trace or applying inverse to singular map.

## Public operation
geometry.affine_transform (Q): matrix:Mat,translation:Vec,objects:[GeometryObject],operation:apply|inverse|classify -> transformed_objects,classification,metric_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/affine_transform.rs (proposed)
- crates/kernel/tests/affine_transform_geo_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-030: [geometric predicates and construction certificates](../../research/13_GEOMETRY.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
