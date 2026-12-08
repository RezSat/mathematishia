# MAT-LIN-1201 — Certified preconditioned conjugate gradient for sparse SPD systems

v1 | specification_drafted | linear_algebra | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0702, MAT-LIN-0701, MAT-NUM-0701. Owner assigns execution. Extended scope X-102.

## Mathematical contract and implementation algorithm
For sparse SPD rational A, verify SPD via strict positive diagonal dominance or supplied exact factor certificate; preconditioner M=diag(A) positive. r=b−Ax,z=M^-1 r,p=z. α=(r·z)/(p·Ap), x+=αp, r_new=r−αAp, z_new=M^-1 r_new, β=(r_new·z_new)/(r·z), p=z_new+βp. Exact arithmetic reference; rounded implementation must recompute actual residual and certify positive denominators, no exact n-step promise after rounding. Error bound ||x−x*||₂≤||r||₂/λ_lower from independent SPD lower bound (Gershgorin or certified shifted factor). For n>matrix dense cap use sparse diagonal dominance only unless reviewed sparse factor. Optional preconditioned norm certificate uses M diagonal exact. Stop actual bound achieved or cap, partial with candidate and verified residual. n≤512, nnz8192, iterations≤512, cumulative work.

## Derived acceptance keys and adversarial cases
diag(2,100) preconditioner exact, b=(2,100) from0 yields(1,1) one step; A=[[4,1],[1,3]] solution(1/11,7/11) for b=(1,2). Reject nonpositive diag or residual computed only recursively.

## Public operation
matrix.sparse_pcg (Q): matrix:SparseMat,rhs:Vec,initial:Vec,width:Q -> candidate,residual,error_bound_or_unknown,accuracy. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/preconditioned_cg.rs (proposed)
- crates/kernel/tests/preconditioned_cg_lin_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
