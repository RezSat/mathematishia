# MAT-LIN-0303 — Exact LU and rational orthogonal projection

v1 | specification_drafted | linear_algebra | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
For square nonsingular Q A≤16 compute pivoted PA=LU with unit diagonal L; swap previous L columns when row pivot swapped, eliminate using exact rational ratios. Verify permutation, triangularity, unit L, nonzero U diag, equality. Singular matrices return unsupported for this nonsingular slice. For full column rank basis B, projection of v solves (B^T B)c=B^Tv, result Bc, verify residual orthogonal and membership; dependent columns first derive independent basis from RREF. Do not form numerical normal equations. Reuse ExactVector single direction projection.

## Independently derived public acceptance keys
A=[[2,1],[4,3]] L=[[1,0],[2,1]],U=[[2,1],[0,1]]; [[0,1],[1,0]] requires pivot; project (2,3) onto span(1,1)=(5/2,5/2). Reject forged P, zero pivot, residual only without membership.

## Source and ownership
exact_matrix.rs native vector and matrix operations.
- crates/kernel/src/exact_decompositions.rs (proposed new path)
- crates/kernel/tests/exact_decompositions_mat_lin_0303.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
