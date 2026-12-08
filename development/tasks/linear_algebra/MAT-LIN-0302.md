# MAT-LIN-0302 — Exact rational eigenspaces and diagonalization

v1 | specification_drafted | linear_algebra | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0101, MAT-LIN-0301. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Given rational square A≤8 and verified characteristic polynomial, factor complete rational linear roots only (other roots unresolved). For each λ solve ker(A−λI), verify basis complete via rank/nullity. Algebraic multiplicity from characteristic factor exponent; geometric dimension≤multiplicity. Diagonalize over Q iff total dimensions n; build V columns and D diagonal, verify AV=VD and invertible V. If complete rational roots and insufficient geometric dimensions -> not diagonalizable; if unresolved factors -> unsupported over broader fields, not false negative. No numeric eigenvectors.

## Independently derived public acceptance keys
diag(2,2,3) eigenvalue2 dim2; [[1,1],[0,1]] multiplicity2 eigenspace span(1,0), not diagonalizable; [[0,−1],[1,0]] no rational eigenvalues, not claim no complex roots. Reject zero eigenvector or missing multiplicity.

## Source and ownership
exact_matrix.rs, characteristic polynomial draft.
- crates/kernel/src/eigenspaces.rs (proposed new path)
- crates/kernel/tests/eigenspaces_mat_lin_0302.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-027: [eigenvalues and eigenvectors](../../research/12_LINEAR_ALGEBRA.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
