# MAT-TRN-1203 — Certified real orthogonal polynomials and quadrature recurrences

v1 | specification_drafted | transforms | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0804, MAT-SER-0302. Owner assigns execution. Extended scope X-114.

## Mathematical contract and implementation algorithm
Generate Legendre P_n via prior recurrence, Chebyshev T0=1,T1=x,T_(n+1)=2xT_n−T_(n−1); Hermite physicists H0=1,H1=2x,H_(n+1)=2xH_n−2nH_(n−1); Laguerre L0=1,L1=1−x,(n+1)L_(n+1)=(2n+1−x)L_n−nL_(n−1). Verify recurrence and coefficient identities; orthogonality tests exact moments: Legendre uniform [-1,1], Chebyshev weight1/sqrt(1−x²) moments odd0 even π C(2k,k)/4^k, Hermite e^-x² moments odd0 even √π (2k)!/(4^k k!), Laguerre e^-x moments k!. Normalize symbolic π/√π factors separately, verify pair orthogonality and squared norm via exact polynomial product. General theorem primary reference review; finite recurrence exact by definition even if orthogonality proof pending. n≤32, coefficient/work caps, no general Gaussian quadrature weights until separate theorem.

## Derived acceptance keys and adversarial cases
T3=4x³−3x; H2=4x²−2; L2=1−2x+x²/2. Legendre P2=(3x²−1)/2, norm²2/5. Reject probabilists Hermite convention mixed with physicists.

## Public operation
special.orthogonal_polynomial (Q): family:legendre|chebyshev_t|hermite_phys|laguerre,degree:N -> polynomial,recurrence_and_orthogonality_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/orthogonal_polynomials.rs (proposed)
- crates/kernel/tests/orthogonal_polynomials_trn_1203.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
