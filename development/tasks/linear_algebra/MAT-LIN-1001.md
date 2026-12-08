# MAT-LIN-1001 — Certified Householder QR by exact rational reflector reference

v1 | specification_drafted | linear_algebra | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0304, MAT-NUM-0701, MAT-LIN-0801. Owner manages implementation. Extended scope X-047.

## Mathematical contract and implementation algorithm
For A∈Q^(m×n), m≥n, column k trailing x, skip exactly zero x. Enclose ||x|| via certified sqrt of exact squared norm. Pick rational s close to sign(x0)||x|| (sign0=+1), v=x+s e1≠0. H=I−2vvᵀ/(vᵀv) exactly orthogonal even when s approximate. Apply H to trailing rows of full working matrix and accumulate Q with embedded reflectors. Approximate s leaves nonzero subdiagonal entries: retain them until defining R as upper-trapezoidal truncation of QᵀA. Independently compute E=A−QR and certify ||E||F and ||QᵀQ−I||F (zero for exact reference). Rounded-update variant must verify actual stored Q,R separately. Refine sqrt precision at most4 times; cap m64,n32 and bit/work. Certify full rank via positive lower singular bound from block symmetric inertia or exact rank reference, not tolerance. Return requested/achieved error; no performance claim.

## Derived acceptance keys and adversarial tests
[3;4] yields norm5 and exact QR; I exact. [[1,1],[0,0]] rank1. Reject deleted subdiagonal without residual, m<n outside slice, zero reflector division.

## Proposed public route
matrix.householder_qr (Q): matrix:Mat,width:Q -> Q,R,residual_bound,orthogonality_bound,rank_status. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/householder_qr.rs (proposed)
- crates/kernel/tests/householder_qr_lin_1001.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)

## Certification capacity clarification
The proposed 64×32 candidate cap is not an extension of existing matrix allocations or MAT-LIN-0801's order-32 inertia bound. Preflight actual admitted backend dimensions, including m+n for symmetric block inertia, before constructing a matrix. A reviewed exact rational Gram matrix AᵀA may be used for certification only: its eigenvalue counts at s² are obtained by exact inertia of AᵀA−s²I, with nullity counted separately; square-root enclosures give singular intervals and multiplicities. For wide matrices apply the transposed equivalent. This is not a floating normal-equations candidate solver. If the exact Gram backend or active matrix/bit/work caps do not admit this path, return the documented partial/resource outcome, never rank or complete spectrum inferred from tolerance. Require exact rank/nullity or complete verified eigenvalue counts for a complete claim.
