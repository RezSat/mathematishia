# MAT-LIN-0501 — Exact rational Gram-Schmidt orthogonal basis and QR witnesses

v1 | specification_drafted | linear_algebra | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
For rational column vectors v_j, process w_j=v_j−Σ_{i accepted}(v_j·u_i)/(u_i·u_i)u_i; if w_j=0 dependent and record exact representation, else accept. Verify pairwise orthogonality, span both directions and nonzero accepted norms, rank count. Orthonormal q_i=u_i/sqrt(norm²) as exact radical symbolic, R=q_i·v_j; verify QR via rational unnormalized factors U D or exact algebraic arithmetic when supported. No numerical stability claim for classical GS, numerical QR separate. dim≤16, columns≤16.

## Coordinator-derived public acceptance keys
v1=(1,1),v2=(1,0) ->u1=(1,1),u2=(1/2,−1/2); duplicate columns one basis; zero vector ignored. Reject normalization of zero and noncomplete span.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/orthogonal_basis.rs (proposed path)
- crates/kernel/tests/orthogonal_basis_mat_lin_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-029: [rational vectors and affine intersections](../../research/13_GEOMETRY.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
