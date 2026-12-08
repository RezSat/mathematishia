# MAT-ALG-1103 — Fraction-free polynomial subresultant and gcd reference

v1 | specification_drafted | algebra | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0204, MAT-ALG-0207. Owner assigns execution. Extended scope X-068.

## Mathematical contract and implementation algorithm
For A,B∈Z[x], B≠0, deg A=m≥n=deg B, compute pseudo-division with R=A,Q=0,e=0. While deg R≥n: c=lcB,a=lcR,k=degR−n; Q←cQ+a x^k; R←cR−a x^k B; e++. After loop multiply Q,R by c^(m−n+1−e), certificate c^(m−n+1)A=BQ+R and degR<n. Primitive pseudo-remainder sequence for gcd: remove positive content and normalize leading sign after each nonzero remainder, repeat degree descent; over Q scaling units preserves gcd. Verify final gcd divides originals and Q[x] Bézout certificate from existing extended gcd. For resultant use existing Sylvester exact value; no claim full optimized subresultant PRS until scaling formula separately reviewed. Compare coefficient growth vs rational Euclid. n≤64 only if checked polynomial cap allows; preflight c powers and bits.

## Derived acceptance keys and adversarial cases
A=x²+1,B=2x+1: c²A=(2x+1)(2x−1)+5. gcd(2x²−2,4x−4) monic x−1. Reject missing final c power, zero divisor or primitive content confused with integer gcd.

## Public operation
polynomial.pseudo_divrem (Z): left:IntegerPoly,right:IntegerPoly -> scale:Z,quotient,remainder,primitive_gcd optional. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/polynomial_pseudo_division.rs (proposed)
- crates/kernel/tests/polynomial_pseudo_division_alg_1103.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
