# MAT-LIN-1302 — Certified generalized symmetric eigenvalues for SPD mass matrices

v1 | specification_drafted | linear_algebra | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-1301, MAT-LIN-0801, MAT-LIN-0802. Owner assigns execution. Extended scope X-144.

## Mathematical contract and implementation algorithm
For symmetric rational A and symmetric positive definite B, solve A v=λ B v. Certify B SPD via LDL; congruence B^-1/2 A B^-1/2 symmetric (theorem, not explicit exact square root required). Inertia of A−tB equals inertia of transformed C−tI, so exact rational inertia counts bracket eigenvalues with multiplicities. Global |λ|≤||A||₂/λ_min(B), certify positive B lower via shifted LDL or Gershgorin, norm A≤max row absolute for symmetric. Bisect as MAT-LIN-0801; cap matrix order32, no dense block expansion beyond cap. For eigenvector candidate v, residual r=A v−λ Bv, transformed residual norm≤||r||/sqrt(λ_min B), norm transformed v=sqrt(v^T Bv); distance bound. B-orthogonality for different eigenvalues, repeated subspace nonunique. No generalized nonsymmetric pencil or singular B.

## Derived acceptance keys and adversarial cases
A=diag(2,6),B=diag(1,2) eigen2,3; B=I previous symmetric. B singular invalid for this scope. Reject treating generalized eigenvalue as ordinary eigenvalue of A.

## Public operation
matrix.generalized_symmetric_spectrum (R): A:Mat,B:Mat,width:Q -> eigenvalue_intervals,multiplicity_counts,spd_and_inertia_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/generalized_eigen.rs (proposed)
- crates/kernel/tests/generalized_eigen_lin_1302.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-027: [eigenvalues and eigenvectors](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
