# MAT-LIN-1203 — Certified Lanczos/Ritz candidates for symmetric sparse matrices

v1 | specification_drafted | linear_algebra | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0701, MAT-LIN-0802, MAT-NUM-0701. Owner assigns execution. Extended scope X-104.

## Mathematical contract and implementation algorithm
Input symmetric sparse rational A, start v≠0. Exact reference build orthogonal (unnormalized rational) Krylov basis q_i by full reorthogonalization A q_j against all prior; stop zero residual or max k≤16. Store Q columns, diagonal G=Q^TQ positive and H=Q^T A Q symmetric. Generalized Ritz eigenpairs H y=λ G y; transform with certified diagonal sqrt G^-1/2 to symmetric tridiagonal/dense small interval problem, or exact generalized determinant det(H−λG) algebraic roots and field nullspace. Lift v=Q y, compute true residual A v−λv and certify distance to actual eigenvalue; cluster association only with independent spectral count/gap. Ritz extremal values variational bounds for λ_min≤min Ritz and λ_max≥max Ritz, not full spectrum. For large sparse n beyond inertia cap use Gershgorin outer bounds or no cluster count. Cap n512,k16,nnz8192, bit/work. Rounded Lanczos reorthogonalization performance follow-on, no full eigenbasis claim.

## Derived acceptance keys and adversarial cases
A diagonal(1,3), start(1,1), k2 spans full, Ritz1,3. Start(1,0) only eigen1, no claim eigen3 absent. Reject vector residual0 used to count all eigenvalues.

## Public operation
matrix.sparse_ritz (R): matrix:SparseMat,start:Vec,subspace:N,width:Q -> ritz_values,vector_residuals,outer_spectral_bounds,coverage_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/sparse_ritz.rs (proposed)
- crates/kernel/tests/sparse_ritz_lin_1203.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-027: [eigenvalues and eigenvectors](../../research/12_LINEAR_ALGEBRA.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
