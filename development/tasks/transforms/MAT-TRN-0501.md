# MAT-TRN-0501 — Fourier coefficients of piecewise rational polynomials on a period

v1 | specification_drafted | transforms | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0306, MAT-TRI-0302. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Period 2π, pieces polynomial in normalized u=x/π with rational breakpoints in [−1,1], complete partition a.e. Compute a_n=(1/π)∫f cos(nx), b_n similarly, a0; use u substitution and polynomial×sin/cos integration by parts, endpoint exact angles π times rationals represented symbolically if not special. Verify piece coverage, endpoint evaluation and recurrence. Return first N coefficients, not full pointwise convergence; Dirichlet convergence to average of one-sided limits requires theorem review separately. N≤32,pieces≤16,deg≤4, no arbitrary function.

## Coordinator-derived public acceptance keys
f(x)=x on (−π,π): a_n=0,b_n=2(−1)^(n+1)/n; f=1 constant a0=2,others0; square wave odd has b_n=4/(π n) odd n, even0. Reject wrong period normalization or endpoint value affects integral.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/fourier_piecewise.rs (proposed path)
- crates/kernel/tests/fourier_piecewise_mat_trn_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-022: [transform contracts](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
