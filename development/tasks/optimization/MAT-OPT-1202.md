# MAT-OPT-1202 — Verified nonlinear least-squares trust-region candidate and local certificate

v1 | specification_drafted | optimization | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0901, MAT-NUM-0802, MAT-LIN-1101. Owner assigns execution. Extended scope X-107.

## Mathematical contract and implementation algorithm
For residual vector r(x) rational polynomials, objective f=1/2Σr_i². At candidate x, compute J, solve damped Gauss–Newton (J^T J+λI) Δ=−J^T r for rational λ>0; exact matrix solve, choose bounded step by backtracking until actual exact objective decreases and within domain box. Candidate generation only. For local minimizer certification in box X, compute ∇f=J^T r and Hessian J^TJ+Σr_i Hess r_i; use interval contraction root test on ∇f and certified SPD Hessian lower on X (e.g. Gershgorin) to prove unique stationary point in box, strict local minimizer, distance/gap bound via strong convexity on X. If X boundary possible root must interior for unconstrained local claim; no global optimum absent global cert. Report candidate/error, model status, no inference. d≤4,m≤32, iter≤128, λ schedule bounded.

## Derived acceptance keys and adversarial cases
r=(x−1,2x−2) minimum1 exact; r=x²−1 has minima±1, starting near+1 cert only local, x0 stationary maximum not min. Reject interpreting zero gradient as global or omitted residual Hessian term.

## Public operation
optimization.nonlinear_least_squares (R): residuals:[MVPoly],initial:Vec,box:Box,tolerance:Q -> candidate,objective,local_optimality_certificate_or_unknown. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/nonlinear_least_squares.rs (proposed)
- crates/kernel/tests/nonlinear_least_squares_opt_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
