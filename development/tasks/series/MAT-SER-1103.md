# MAT-SER-1103 — Exact Padé approximation and formal rational reconstruction

v1 | specification_drafted | series | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0302, MAT-LIN-0301. Owner assigns execution. Extended scope X-075.

## Mathematical contract and implementation algorithm
Given coefficients c_0..c_(m+n), find denominator Q=1+Σ_{j=1}^n q_j x^j with coefficients of Q C above m through m+n zero: Σ q_j c_(k−j)=−c_k, absent indices0. Solve exact linear system, choose deterministic particular with free params0, form P=trunc_m(Q C). Verify Q(0)=1, degree caps, residual divisible x^(m+n+1). If inconsistent, report no normalized approximant for requested degrees; optional deficient type lower order separately. Reduce gcd and normalize Q(0) without changing approximation. Any two valid approximants equal rationally since P1Q2−P2Q1 degree≤m+n and vanishes to higher order. Formal accuracy only; analytic error requires actual f remainder and denominator nonzero bound. m,n≤16, coeff cap.

## Derived acceptance keys and adversarial cases
exp coefficients 1,1,1/2 [1/1] ->(1+x/2)/(1−x/2); [0/1] of series x has inconsistency since constant0 and x coeff1. 1/(1−x) recovers exact rational generating function if separately known. Reject claim global error from residual.

## Public operation
series.pade (Q): coefficients:Vec,numerator_degree:N,denominator_degree:N -> rational_approximation,formal_order,linear_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/pade.rs (proposed)
- crates/kernel/tests/pade_ser_1103.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
