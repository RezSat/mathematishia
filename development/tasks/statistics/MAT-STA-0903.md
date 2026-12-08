# MAT-STA-0903 — Exact covariance matrix and principal component spectral analysis

v1 | specification_drafted | statistics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0703, MAT-LIN-0802, MAT-STA-0305. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-041.

## Mathematical contract and implementation algorithm
Input rational observations rows n≥2, features p≤8. Center by exact column mean, sample covariance C=X_c^T X_c/(n−1) (population optional named), symmetric PSD via Gram. Eigenvalues sorted descending with exact selected roots or certified intervals; explained variance ratio λ_i/trace C when trace>0, zero variance degenerate. For exact rational eigenspaces use verified orthogonal basis, normalized components algebraic; approximate eigenvectors with certified residual/gap from MAT-LIN-0802, repeated eigenvalue subspace not unique axes. Scores X_c V, reconstruction for selected subspace, exact or interval; sign convention first nonzero component positive only for unique isolated vector (if interval sign unknown, no canonical sign). No standardization unless explicit using positive variance, no inference/causation. n≤256,p≤8, exact bits.

## Derived acceptance keys and adversarial tests
rows(−1,−1),(1,1): sample C=[[2,2],[2,2]], eigen4,0, first loading(1,1)/√2, explained1. Constant rows trace0 ratios undefined. diag equal eigenvalues arbitrary orthonormal basis; reject false unique component.

## Source and proposed exclusive ownership
Exact covariance, symmetric spectrum and subspace tasks.
- crates/kernel/src/pca.rs (proposed path)
- crates/kernel/tests/pca_mat_sta_0903.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
