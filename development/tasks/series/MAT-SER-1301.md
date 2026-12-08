# MAT-SER-1301 — Bounded creative telescoping search for hypergeometric binomial sums

v1 | specification_drafted | series | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0601, MAT-SER-0602, MAT-SER-0603, MAT-LIN-0301. Owner assigns execution. Extended scope X-137.

## Mathematical contract and implementation algorithm
For symbolic integer n,k finite-support hypergeometric t(n,k) with rational shift ratios t(n+i,k)/t(n,k), t(n,k+1)/t(n,k) valid on interior, seek recurrence Σ_{i=0}^r p_i(n)t(n+i,k)=G(n,k+1)−G(n,k), G=R(n,k)t(n,k). Admit fixed r≤3,p_i degrees≤4, R numerator bivariate degree≤6 over a supplied checked denominator D(n,k) (derive candidate denominator from shift factors; no completeness claim for denominator choice). Clear symbolic denominators only for interior identity; equate polynomial coefficients in n,k to homogeneous Q linear system for p_i and R numerator. Find nonzero nullspace solution with some p_i≠0, normalize; verify rational identity and moving boundary identities independently using MAT-SER-0603. Then recurrence for sums with initial values and nonzero leading p_r on n≥N. If no candidate, return bounded_search_failed, not no recurrence. For closed form candidate verify recurrence+initials. Cap unknowns≤128, polynomial terms≤2048, r3, attempts≤16.

## Derived acceptance keys and adversarial cases
Σ C(n,k)=2^n recurrence S_(n+1)−2 S_n=0 with certificate from Pascal; Σ k C(n,k)=n2^(n−1) verify separately. Reject solution with all p_i=0, denominator zero at boundary not handled, search failure labeled nonexistence.

## Public operation
series.creative_telescoping (Q): summand:HypergeometricSpec,order:N,coefficient_degree:N,denominator:MVPoly optional -> recurrence_or_search_failed,rational_and_boundary_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/creative_telescoping_search.rs (proposed)
- crates/kernel/tests/creative_telescoping_search_ser_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
