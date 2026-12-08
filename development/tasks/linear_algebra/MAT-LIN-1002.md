# MAT-LIN-1002 — Certified least-squares candidate and full-rank error bound

v1 | specification_drafted | linear_algebra | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-1001, MAT-LIN-0801, MAT-NUM-0308. Owner manages implementation. Extended scope X-048.

## Mathematical contract and implementation algorithm
For m≥n rational A,b use QR candidate from backsubstitution in leading triangular R, not normal-equation solve. Compute g=Aᵀ(Ax−b) exactly. Certify σ_min≥s>0 by block symmetric inertia or exact LDL of AᵀA−s²I positive definite (certification only). Then unique minimizer and ||x−x*||2≤||g||2/s², objective gap for f=||Ax−b||²/2 ≤||g||²/(2s²). Enclose sqrt outward. Report observation residual separately from gradient; normalize backward residual with explicit zero denominator policy. Refine up to8 attempts, m64,n32; if rank deficient return certified rank/nonunique or defer exact affine solution, not pseudoinverse.

## Derived acceptance keys and adversarial tests
A=[[1,0],[1,1],[1,2]],b=(1,2,2) ->(7/6,1/2), residual²1/6. A=[1;1],b=(0,2) ->x1, g0 although residual nonzero. Reject unproved s>0.

## Proposed public route
matrix.least_squares_certified (Q): matrix:Mat,rhs:Vec,width:Q -> candidate,gradient_residual,error_bound,rank_status. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/verified_least_squares.rs (proposed)
- crates/kernel/tests/verified_least_squares_lin_1002.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## Certification capacity clarification
The proposed 64×32 candidate cap is not an extension of existing matrix allocations or MAT-LIN-0801's order-32 inertia bound. Preflight actual admitted backend dimensions, including m+n for symmetric block inertia, before constructing a matrix. A reviewed exact rational Gram matrix AᵀA may be used for certification only: its eigenvalue counts at s² are obtained by exact inertia of AᵀA−s²I, with nullity counted separately; square-root enclosures give singular intervals and multiplicities. For wide matrices apply the transposed equivalent. This is not a floating normal-equations candidate solver. If the exact Gram backend or active matrix/bit/work caps do not admit this path, return the documented partial/resource outcome, never rank or complete spectrum inferred from tolerance. Require exact rank/nullity or complete verified eigenvalue counts for a complete claim.
