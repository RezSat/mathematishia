# MAT-LIN-1102 — Exact rational canonical form invariant factors

v1 | specification_drafted | linear_algebra | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-1004, MAT-ALG-0901. Owner assigns execution. Extended scope X-089.

## Mathematical contract and implementation algorithm
For n≤6, compute polynomial matrix tI−A over Q[t]; Smith form via Euclidean row/column polynomial operations, using degree descent analog integer MAT-ADV-0701. Track unimodular U,V (det nonzero constant), diagonal monic d_i with d_i|d_(i+1), units removed. Verify U(tI−A)V=diag, determinant units, product d_i char poly, largest invariant factor minimal polynomial cross-check. Return invariant factors and block companion canonical matrix (column convention t action on basis1,t,...). Similarity theorem via module presentation; do not claim explicit similarity matrix until checked P invertible and AP=PC; optional solve linear intertwiner search only candidate. No numerical Jordan. Polynomial degree cap16, operations≤4096, coefficient bit cap.

## Derived acceptance keys and adversarial cases
diag(2,2) invariant factors t−2,t−2; Jordan [[2,1],[0,2]] single (t−2)²; diag(2,3) single (t−2)(t−3). Reject nonconstant determinant of U or incorrect divisibility.

## Public operation
matrix.rational_canonical (Q): matrix:Mat -> invariant_factors,companion_blocks,smith_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/rational_canonical.rs (proposed)
- crates/kernel/tests/rational_canonical_lin_1102.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
