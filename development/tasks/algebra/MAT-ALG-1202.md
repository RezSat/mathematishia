# MAT-ALG-1202 — Certified modular polynomial gcd with reconstruction and degree checks

v1 | specification_drafted | algebra | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0903, MAT-ALG-1103, MAT-ALG-1201. Owner assigns execution. Extended scope X-097.

## Mathematical contract and implementation algorithm
Clear rational denominators, take primitive integral A,B. Good prime p excludes leading coefficients of A,B; reduction preserves degrees. Compute monic gcd g_p over Fp, track smallest observed degree d; true Q gcd degree≤d since primitive common divisor remains same degree at such prime (its lc divides lc A,B). Discard higher-degree samples, reset CRT when smaller degree observed. For same d reconstruct monic rational coefficients via CRT and rational reconstruction candidate bounds; no fixed completeness guarantee unless reviewed coefficient bound and enough primes. Verify candidate monic g divides both A,B exactly and deg g=d, then true gcd degree≥d and ≤d, proves equality. Alternatively degree0 good prime certifies gcd1. If reconstruction fails/cap use exact Euclid. Handle zero polynomials separately. Cap degrees≤32 initially, primes≤32, coefficients bits capped, never claim gcd from congruences only.

## Derived acceptance keys and adversarial cases
A=(x−1)(x+2),B=(x−1)(x+4): g=x−1; bad p2 makes cofactors equal mod2 but p3 separates. A=x²−1,B=x²+1 mod2 gcd degree2, mod3 degree0 -> gcd1. Reject prime dividing leading coefficient or CRT mixes degrees.

## Public operation
polynomial.gcd_modular (Q): left:Poly,right:Poly -> gcd,division_and_modular_degree_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/modular_polynomial_gcd.rs (proposed)
- crates/kernel/tests/modular_polynomial_gcd_alg_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
