# MAT-LIN-1003 — One-sided Jacobi SVD with independent spectral certification

v1 | specification_drafted | linear_algebra | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0402, MAT-LIN-0801, MAT-LIN-0802, MAT-NUM-0701. Owner manages implementation. Extended scope X-049.

## Mathematical contract and implementation algorithm
Maintain B=A V,V=I for m≥n. For columns p,q, α=bp·bp,β=bq·bq,γ=bp·bq. If γ≠0, τ=(β−α)/(2γ), t=sign(τ)/(absτ+sqrt(1+τ²)), τ0 choose1. c=1/sqrt(1+t²),s=ct; rotation bp'=c bp−s bq,bq'=s bp+c bq annihilates exact cross term γ(c²−s²)+(α−β)cs. Approximate half-angle h=s/(1+c) rationally, then c'=(1−h²)/(1+h²),s'=2h/(1+h²) exactly orthogonal. Rotate V likewise. Cyclic sweeps, stop on certified Gram offdiag bound or cap32 sweeps. σ candidates column norms; normalized u only for positive norms; zero singular subspace separate. Independently verify reconstruction and Gram residuals, certify singular intervals/counts using block symmetric inertia, cluster overlaps not unique vectors. Transpose wide A then swap factors; cap m64,n32 and growth. No guaranteed convergence within cap.

## Derived acceptance keys and adversarial tests
diag(3,4) singular4,3; all-ones 2×2 singular2,0; repeated values nonunique. Reject forged V or individual residual asserted full spectrum.

## Proposed public route
matrix.svd_certified (Q): matrix:Mat,width:Q -> singular_intervals,U,V,reconstruction_and_orthogonality_bounds,rank_status. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/jacobi_svd.rs (proposed)
- crates/kernel/tests/jacobi_svd_lin_1003.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-027: [eigenvalues and eigenvectors](../../research/12_LINEAR_ALGEBRA.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## Certification capacity clarification
The proposed 64×32 candidate cap is not an extension of existing matrix allocations or MAT-LIN-0801's order-32 inertia bound. Preflight actual admitted backend dimensions, including m+n for symmetric block inertia, before constructing a matrix. A reviewed exact rational Gram matrix AᵀA may be used for certification only: its eigenvalue counts at s² are obtained by exact inertia of AᵀA−s²I, with nullity counted separately; square-root enclosures give singular intervals and multiplicities. For wide matrices apply the transposed equivalent. This is not a floating normal-equations candidate solver. If the exact Gram backend or active matrix/bit/work caps do not admit this path, return the documented partial/resource outcome, never rank or complete spectrum inferred from tolerance. Require exact rank/nullity or complete verified eigenvalue counts for a complete claim.
