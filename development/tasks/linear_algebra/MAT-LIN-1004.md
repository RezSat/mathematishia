# MAT-LIN-1004 — Exact matrix minimal polynomial via first Krylov dependence

v1 | specification_drafted | linear_algebra | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-LIN-0501. Owner manages implementation. Extended scope X-055.

## Mathematical contract and implementation algorithm
For rational n×n A flatten I,A,…,A^d row-major. For d=1..n solve [vec I,…,vec A^(d−1)] c=−vec A^d. First consistent yields monic m(t)=t^d+Σc_i t^i. Verify rank d of preceding columns and m(A)=0 by Horner; Cayley–Hamilton ensures d≤n. If work exceeded unresolved. Optional characteristic polynomial divisibility. Matrix power t^k mod m by binary modular exponentiation then evaluate at A; negative k only if m(0)≠0 and inverse residue verified. Cap n12, exponent bits64.

## Derived acceptance keys and adversarial tests
diag(2,2,3) m=(t−2)(t−3); Jordan [[2,1],[0,2]] m=(t−2)²; zero m=t; I m=t−1. Reject annihilation alone as minimality.

## Proposed public route
matrix.minimal_polynomial (Q): matrix:Mat,exponent:Z optional -> monic_polynomial,annihilation_and_minimality_certificate,power optional. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/matrix_minpoly.rs (proposed)
- crates/kernel/tests/matrix_minpoly_lin_1004.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
