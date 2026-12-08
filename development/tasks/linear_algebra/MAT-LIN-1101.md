# MAT-LIN-1101 — Exact Moore–Penrose pseudoinverse via rank factorization

v1 | specification_drafted | linear_algebra | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-LIN-0501. Owner assigns execution. Extended scope X-088.

## Mathematical contract and implementation algorithm
For rational m×n A rank r from exact RREF, pick independent columns C (m×r), solve C R=A columnwise, R r×n full row rank (pivot columns identity). If r0 A+=zero n×m. Else A+=R^T(RR^T)^−1(C^TC)^−1 C^T, exact checked inverses of SPD Gram matrices. Derive from full rank factorization and verify all four Penrose identities A A+ A=A, A+ A A+=A+, (A A+)^T=A A+, (A+ A)^T=A+ A. Unique by theorem review. x=A+b least-norm least-squares: verify normal residual and x in rowspace, then any alternative differs null component orthogonal. Exact rational reference, not numerical stable algorithm. m,n≤16, bit/work.

## Derived acceptance keys and adversarial cases
A=[[1,1],[1,1]], A+=all1/4; A=[1,1], b=2 gives x=(1,1). Zero matrix shape reversed. Reject rank threshold, missing Penrose symmetry.

## Public operation
matrix.pseudoinverse_exact (Q): matrix:Mat,rhs:Vec optional -> pseudoinverse:Mat,least_norm_solution optional,penrose_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/rational_pseudoinverse.rs (proposed)
- crates/kernel/tests/rational_pseudoinverse_lin_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
