# MAT-TRN-0303 — Continuous Fourier and special-function numerical design

v1 | research_required | transforms | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0104, MAT-NUM-0001. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Specify Fourier transform convention ∫f(t)e^(−iωt)dt and inverse1/(2π); derive Gaussian transform using differentiation under integral/dominated convergence and ∫e^-t²=sqrtπ, exponentially decaying one-sided function 1/(a+iω), a>0. Special functions: gamma positive rational via recurrence + integral tail enclosure, beta via gamma ratio or endpoint-controlled integration; distinguish poles/analytic continuation and real domains. Select certified exp/log/quadrature bounds with explicit tail theorem; do not equate asymptotic series with convergence. Deliver proof of Gaussian normalization, gamma tail truncation and error budget, and separate implementation slices for real positive/complex continuation.

## Independently derived public acceptance keys
F[e^-t²]=sqrtπ e^-ω²/4; F[e^-at 1_{t≥0}]=1/(a+iω); Γ(1/2)=sqrtπ, Γ(0) pole; B(1/2,1/2)=π. Reject sign/2π convention, negative a, unstated branch.

## Source and ownership
Reuse existing Integer/Rational, DomainExpression and EvaluationContext; inspect the pinned source tree and existing API/tests before implementation. No dedicated implementation claimed from file names alone.
- development/architecture/MAT-TRN-0303.md (proposed new path)
Deliver reviewed decision, precise theorem/preconditions, counterexamples, proof sketch checked against original sources, representations, resource/termination policy and follow-on implementation slices; no production implementation or completeness claim.

## Public and acceptance gates
Specify future Rust/CLI/Python request/result/diagnostic semantics and migration constraints; independent mathematical review required.

## Research references
- ALG-023: [Gamma/Beta exact values and numerical branch requirements](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
