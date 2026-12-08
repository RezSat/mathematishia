# MAT-SOL-1101 — Rational univariate representation of finite radical systems

v1 | specification_drafted | equations | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-1102, MAT-ALG-0213, MAT-ALG-0201, MAT-ALG-0401, MAT-LIN-1004. Owner assigns execution. Extended scope X-067.

## Mathematical contract and implementation algorithm
For verified finite radical quotient A dimension d≤8, choose linear form ℓ=Σ c_i x_i, c_i small integers (try c_i powers of k for k=0..32, include one-variable case). Mℓ=Σc_i M_i. Compute Krylov vectors v_j=Mℓ^j*1, j=0..d−1. If rank d, ℓ generates A; solve coefficients h monic deg d satisfying Mℓ^d*1+Σh_j v_j=0 and coordinate representations x_i=Σa_ij ℓ^j by exact linear solves. Verify h square-free, ℓ relation, all original generator substitutions vanish mod h, and inverse algebra maps: quotient dimension d and basis rank d guarantee isomorphism Q[t]/h≅A. If no separating form in cap return unresolved; no failure→empty. All real points correspond to real roots t (real coordinates imply real ℓ); all complex roots via verified complex isolation and selected arithmetic; retain source guards evaluated at each root. If ideal nonradical first radicalize; original zero set unchanged but multiplicities not inferred from radical. d≤8, n≤4, linear forms≤33, bit cap; complete only with all roots and guards.

## Derived acceptance keys and adversarial cases
I=<x²−2,y−x> d2, ℓ=x gives h=t²−2, x=y=t. I=<x²−1,y²−1>, ℓ=x alone rank2 fails, ℓ=x+2y separates four roots −3,−1,1,3. Reject rank-deficient form asserted complete; guards remove matching roots.

## Public operation
equation.zero_dimensional_rur (R|C): generators:[MVPoly],variables:[S],guards:[PolynomialRelation] optional -> univariate_polynomial,coordinate_polynomials,selected_root_tuples,completeness. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/rur_system.rs (proposed)
- crates/kernel/tests/rur_system_sol_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
