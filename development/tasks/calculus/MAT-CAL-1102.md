# MAT-CAL-1102 — Rational-coefficient logarithmic tower polynomial primitive ansatz

v1 | specification_drafted | calculus | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0902, MAT-CAL-1101. Owner assigns execution. Extended scope X-071.

## Mathematical contract and implementation algorithm
Let t=ln x, x>0, D t=1/x, R=Σ_{j=0}^n r_j(x)t^j with Q rational coefficients. Seek primitive G=Σ_{j=0}^{n+1} g_j(x)t^j with rational coefficients. If G degree m>n+1, top derivative g_m'=0 => g_m constant≠0; next equation g_(m−1)'=−m g_m/x impossible for rational primitive by simple residue, so degree≤n+1. Descend coefficients: g_(n+1)=unknown constant C; equation g_j'=r_j−(j+1)g_(j+1)/x. At each step RHS affine in existing constant unknowns. Hermite-reduce each affine coefficient separately using common denominator; require all residual coefficient rational linear constraints zero. Integrate rational parts, add new constant parameter, solve exact accumulated linear system, specialize; verify D G=R. Negative proof if linear inconsistency establishes no polynomial-in-ln primitive with rational coefficients, NOT full elementary nonelementarity. For rational-in-t primitive, normal poles derivative raises order; do not claim exclusion of all poles until reviewed special-factor analysis. n≤6,x degree≤8, affine params≤8 and caps.

## Derived acceptance keys and adversarial cases
∫(ln x)/x=(ln x)²/2; ∫ln x=x ln x−x; ∫ln x/(x−1) generally no rational-coefficient polynomial ansatz, can demonstrate residual at x1 in top coefficient. Reject picking arbitrary constant prematurely or classifying no ansatz as nonelementary.

## Public operation
calculus.log_tower_polynomial_primitive (R): coefficients:[RationalPoly],variable:S -> primitive_or_no_polynomial_ansatz,linear_and_derivative_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/log_tower_poly_primitive.rs (proposed)
- crates/kernel/tests/log_tower_poly_primitive_cal_1102.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-056: [Hermite reduction over characteristic-zero rational functions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
