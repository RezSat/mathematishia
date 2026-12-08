# MAT-APP-1201 — Exact linear state-space controllability, observability and transfer functions

v2 | specification_drafted | applied | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-LIN-1004, MAT-ALG-1103, MAT-ALG-0401. Owner assigns execution. Extended scope X-110.

## Mathematical contract and implementation algorithm
For constant rational continuous-time system x'=A x+B u, y=Cx+D u, dimensions n≤8, input/output≤4. Construct controllability matrix [B,AB,...,A^(n−1)B], observability stacked [C;CA;...;CA^(n−1)], exact ranks; Kalman tests theorem reviewed. Transfer function G(s)=C(sI−A)^−1B+D with rational-function polynomial matrix inverse via adjugate/determinant or verified linear solve over Q(s), verify (sI−A)X=B and G identity. ROC for zero-state causal Laplace Re s>spectral abscissa of A sufficient, actual poles may cancel; do not infer internal stability from canceled transfer poles. Internal stability iff all eigenvalues Re<0 via complete complex characteristic roots and exact sign of real part; unresolved axis sign explicit. Cap degree8, exact work.

## Derived acceptance keys and adversarial cases
A=[−2],B=C=1,D0 ->1/(s+2), controllable/observable rank1, stable. A=diag(−1,1),B=(1,0),C=(1,0) transfer stable but internal unstable. Reject controllability from rankB alone.

## Public operation
control.state_space (Q|C): A:Mat,B:Mat,C:Mat,D:Mat -> controllability_rank,observability_rank,transfer_matrix,internal_stability_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/state_space.rs (proposed)
- crates/kernel/tests/state_space_app_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## Dependency reconciliation
Internal stability requires complete certified complex characteristic-root isolation. A root rectangle strictly in the left/right half-plane certifies strict sign; any unresolved axis crossing keeps stability unresolved unless exact algebraic axis membership is separately verified. A proved root with nonnegative real part proves not asymptotically stable. Never infer axis sign by rounded approximation.
