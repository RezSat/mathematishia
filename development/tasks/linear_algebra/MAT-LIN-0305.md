# MAT-LIN-0305 — Polynomial matrix entries and bounded tensor contraction

v1 | specification_drafted | linear_algebra | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Represent symbolic matrix as fixed shape Q[x] entries, no arbitrary Expr coefficient ring. Addition/multiplication by checked polynomial ops, determinant by fraction-free Bareiss with exact division, row pivot, zero pivot singular; division failure is invariant error. Tensor Q dense shape rank<=4, each axis<=8, checked product<=4096, row-major index; contraction between two explicitly chosen equal-sized axes sum over common index, remaining axes order documented. Verify determinant small expansion and tensor coefficient sums; no Einstein notation parser, symbolic inverse guards separate. Matrix n<=6, degree<=8 each.

## Independently derived public acceptance keys
det [[x,1],[1,x]]=x²−1; [[x,0],[0,0]] det0; contract (2,3) matrix by (3,2) equals matrix product; dimension mismatch rejects; scalar tensor rank0 distinct from empty.

## Source and ownership
RationalPolynomial and exact_matrix.rs existing.
- crates/kernel/src/polynomial_tensor.rs (proposed new path)
- crates/kernel/tests/polynomial_tensor_mat_lin_0305.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
