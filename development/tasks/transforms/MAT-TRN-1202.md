# MAT-TRN-1202 — Certified complex contour integrals for rational functions on rectangles

v1 | specification_drafted | transforms | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ADV-0304, MAT-ALG-0601, MAT-ALG-0906. Owner assigns execution. Extended scope X-113.

## Mathematical contract and implementation algorithm
Admit rational P(z)/Q(z) over Gaussian rationals, oriented rational rectangle, reduced numerator/denominator. Certify no boundary pole using exact winding edge gcd. Isolate all denominator roots with multiplicities, select interior via rectangle containment/refinement; if boundary root report undefined contour. For simple root α residue P(α)/Q'(α) exact selected algebraic arithmetic. For repeated root of multiplicity m≤4, expand Q=(z−α)^m S in selected field (or derivative jets Q^(m+j)/factorial), S(α)≠0; coefficient of (z−α)^(m−1) in P/S Taylor jet gives residue. Verify division/jet and exact complex sum. Residue theorem ∮=2π i Σ residues times orientation ±; branch-free rational integrand, no principal-value substitution. Degree≤8, roots≤8, algebraic field arithmetic cap; unresolved roots/field operations partial no exact result.

## Derived acceptance keys and adversarial cases
∮1/z CCW square around0 =2πi; ∮1/z²=0; ∮(z+1)/z²=2πi; rectangle excluding0 integral0; pole on edge undefined. Reject multiplying count by residue for repeated pole or wrong orientation.

## Public operation
complex.contour_rational (C): numerator:ComplexPoly,denominator:ComplexPoly,rectangle:Box,orientation:S -> exact_symbolic_integral,residue_and_root_count_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/contour_residue.rs (proposed)
- crates/kernel/tests/contour_residue_trn_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
