# MAT-LIN-0304 — Numerical Householder QR and least-squares contract

v1 | research_required | linear_algebra | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0001. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Real finite approximate matrices m≥n, n≤64,m≤256; choose reviewed native floating backend/error model. Householder v=x+sign(x0)||x||e1, H=I−2vv^T/(v^Tv), use stable scaled norm, zero column skip; factor Q,R by applying reflectors. Solve full numerical rank least squares via triangular backsolve, rank deficiency explicit tolerance-dependent status, not exact rank. Report residual ||Ax−b||, orthogonality ||Q^TQ−I||, reconstruction relative norm and precision; certify only with proved interval error, otherwise approximate. Compare independently keyed small exact matrices and ill-conditioned cases; no normal equations due squared conditioning. Decide thresholds relative to norm/precision before execution.

## Independently derived public acceptance keys
[[1,0],[1,1],[1,2]], b=(1,2,2) least-squares intercept7/6,slope1/2; exact residual norm sqrt(1/6). Duplicate columns rank deficient; near-dependent columns test conditioning; reject NaN/Inf and zero norm division.

## Source and ownership
exact_matrix.rs rational methods; native numerical backend undecided.
- development/architecture/MAT-LIN-0304.md (proposed new path)
Deliver reviewed decision, precise theorem/preconditions, counterexamples, proof sketch checked against original sources, representations, resource/termination policy and follow-on implementation slices; no production implementation or completeness claim.

## Public and acceptance gates
Specify future Rust/CLI/Python request/result/diagnostic semantics and migration constraints; independent mathematical review required.

## Research references
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
