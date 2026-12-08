# MAT-STA-0304 — Normal, Student t, chi-square and F tail certification design

v1 | research_required | statistics | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0001, MAT-TRN-0303. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Select native certified special-function path: normal CDF via erf or integrated exp with tail bound ∫_z∞e^-t²/2≤e^-z²/2/z for z>0; t/F via regularized incomplete beta, chi-square via incomplete gamma, require reviewed normalization and stable complement evaluation. Quantile monotone bracketing with certified CDF inequalities, finite vs infinite endpoints, distinguish rounding and error; adaptive precision when overlapping target. Specify df positive, noncentral deferred, absolute/tail-relative error and independent high-precision references. Deliver per-distribution implementation slices and theorem/rounding proof, no guessed tolerance.

## Independently derived public acceptance keys
Φ(0)=1/2; symmetry Φ(−z)=1−Φ(z); t with df1 CDF(1)=3/4; χ² df2 survival(x)=e^(−x/2); F(1,1) CDF(1)=1/2. Extreme tails must not round to zero and claim exact.

## Source and ownership
Reuse existing Integer/Rational, DomainExpression and EvaluationContext; inspect the pinned source tree and existing API/tests before implementation. No dedicated implementation claimed from file names alone.
- development/architecture/MAT-STA-0304.md (proposed new path)
Deliver reviewed decision, precise theorem/preconditions, counterexamples, proof sketch checked against original sources, representations, resource/termination policy and follow-on implementation slices; no production implementation or completeness claim.

## Public and acceptance gates
Specify future Rust/CLI/Python request/result/diagnostic semantics and migration constraints; independent mathematical review required.

## Research references
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
