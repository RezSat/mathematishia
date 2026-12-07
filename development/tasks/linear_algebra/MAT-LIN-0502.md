# MAT-LIN-0502 — Certified Cholesky positive definiteness and triangular solve

v1 | specification_drafted | linear_algebra | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-ALG-0212. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Symmetric rational A n≤8. Prefer exact LDL^T: d_j=A_jj−Σ_{k<j} L_jk² d_k; L_ij=(A_ij−Σ_{k<j}L_ik L_jk d_k)/d_j. Require each d_j>0; if nonpositive return NotPositiveDefinite with leading-minor/Sylvester witness (zero pivot cannot continue as SPD). Verify unit lower L, positive diagonal D, A=LDL^T. Cholesky C=L sqrtD with positive roots, exact symbolic/algebraic. Solve by forward/back substitution, verify residual. No semidefinite pivot algorithm or f64 rounding claim.

## Coordinator-derived public acceptance keys
A=[[4,2],[2,3]] L=[[1,0],[1/2,1]],D=(4,2),C=[[2,0],[1,sqrt2]]; [[1,2],[2,1]] d2=−3 not SPD; nonsymmetric invalid. Reject sign or forged factor.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/cholesky.rs (proposed path)
- crates/kernel/tests/cholesky_mat_lin_0502.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
