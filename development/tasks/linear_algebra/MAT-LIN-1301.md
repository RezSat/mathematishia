# MAT-LIN-1301 — Exact sparse Cholesky/LDL factorization with fill and verification caps

v1 | specification_drafted | linear_algebra | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0502, MAT-LIN-0701. Owner assigns execution. Extended scope X-143.

## Mathematical contract and implementation algorithm
For symmetric sparse rational A SPD candidate, use deterministic order (initial natural or min-degree heuristic with recorded permutation). At elimination k, pivot d=A_work[k,k]>0 required; for neighbors i, L_ik=A_ik/d; update symmetric Schur complement A_ij←A_ij−L_ik d L_jk for all neighbor pairs, including new fill, drop exact zeros. Track unit lower L and diagonal D, verify P A P^T=L D L^T by sparse multiplication with work cap; positive D certifies SPD, nonpositive pivot in exact arithmetic for symmetric matrix proves not SPD under leading-principal criterion (or provide witness from partial congruence), resource distinct. Solve triangular substitutions, recompute original residual. Preflight fill nnz≤32768, n≤128, scalar bits/work. No claim sparse factorization always efficient or general indefinite pivoting; compare against dense small cases.

## Derived acceptance keys and adversarial cases
A=[[4,2],[2,3]] L21=1/2,D=(4,2); tridiagonal SPD fill limited natural; A=[[1,2],[2,1]] pivot second−3 not SPD. Reject ignoring fill edge or nonpositive D claimed SPD.

## Public operation
matrix.sparse_ldl (Q): matrix:SparseMat,ordering:S,rhs:Vec optional -> permutation,L,D,spd_status,solution_and_certificate optional. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/sparse_ldl.rs (proposed)
- crates/kernel/tests/sparse_ldl_lin_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
