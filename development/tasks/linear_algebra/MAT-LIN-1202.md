# MAT-LIN-1202 — Bounded GMRES reference with exact Krylov least-squares certificates

v1 | specification_drafted | linear_algebra | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-1101, MAT-LIN-0701, MAT-LIN-1002. Owner assigns execution. Extended scope X-103.

## Mathematical contract and implementation algorithm
For square rational sparse A, r0=b−A x0. Build Krylov basis V_j from r0,A r0,... by exact rational independence and unnormalized Gram–Schmidt (orthogonal, not unit) or rank-revealing elimination; avoid dividing by zero on breakdown. At each j minimize ||r0−A V_j y||₂ using exact pseudoinverse of small matrix or exact normal equations as reference; verify residual orthogonal to column space A V_j, x=x0+V_j y. This is exact minimal residual on Krylov subspace, not guarantee unique global solution. If residual0 and rank proof full, exact solve; if Krylov stagnates/breakdown report certified residual, not no solution. For nonsingular A with bound ||A^-1|| or σ_min independently certified, error≤||r||/σ_min; otherwise no forward accuracy claim. Restart j≤16, cycles≤16, n≤128 sparse, exact bit/work, numerical Arnoldi/Givens later. Compare actual residuals, not only predicted recurrence.

## Derived acceptance keys and adversarial cases
A=[[1,1],[0,2]],b=(1,2),x0=0 ->(0,1) in≤2 independent steps. Singular A diag(1,0),b=(1,1) residual cannot vanish; not proof no solution without rank witness. Reject fake orthogonality or small residual as exact.

## Public operation
matrix.gmres_reference (Q): matrix:SparseMat,rhs:Vec,initial:Vec,subspace:N,width:Q -> candidate,minimal_residual_certificate,forward_error optional. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/gmres_reference.rs (proposed)
- crates/kernel/tests/gmres_reference_lin_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
