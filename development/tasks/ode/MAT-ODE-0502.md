# MAT-ODE-0502 — Linear finite-difference boundary value discretization with honest error status

v1 | specification_drafted | ode | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
For −y''=f(x) on [a,b] rational, Dirichlet y(a)=A,y(b)=B, uniform n intervals n=2..16. Interior tridiagonal 2y_i−y_(i−1)−y_(i+1)=h² f(x_i), include boundaries in rhs. Matrix SPD via sum of squared adjacent differences with zero endpoints; exact solve and residual certificate. If f polynomial, exact analytic solution exists, compare nodal error independently or derive bound h² M4(b−a)²/96 via discrete maximum principle (review constant); do not label numerical continuum exact. Without bound approximate discrete only. Cap n16 exact matrix.

## Coordinator-derived public acceptance keys
f=2,A=B=0,[0,1], y=x(1−x) exact nodes; n2 interior1/4. f=0 linear interpolation exact; invalid n1; reject omitted h² or discrete solution claimed exact continuous.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/bvp_discrete.rs (proposed path)
- crates/kernel/tests/bvp_discrete_mat_ode_0502.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
