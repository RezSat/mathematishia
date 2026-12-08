# MAT-MVC-0502 — Exact constrained extrema on polynomial plane curves research

v1 | research_required | multivariate | priority 73 | expert | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0305, MAT-SOL-0306. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
For f,g∈Q[x,y], compact feasible g=0 with supplied certified bounding box, classify regular ∇g≠0 vs singular. Regular extrema satisfy g=0 and f_x g_y−f_y g_x=0; singular candidates g=g_x=g_y=0 must also included. Solve finite polynomial systems via reviewed triangular/CAD; if positive-dimensional critical set, do not enumerate finitely; use CAD constant-on-connected critical strata theorem or unresolved. Verify compactness, coverage, exact value comparisons; degree≤4, cap128 cells. Deliver theorem and bounded implementation slices, not general global optimization claim.

## Coordinator-derived public acceptance keys
f=x+y on unit circle gives extrema ±sqrt2 at matching ±1/sqrt2; singular feasible g=x²+y²=0 at origin must not lost; f constant on circle infinite optimizers. Reject regular-only proof.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- development/architecture/MAT-MVC-0502.md (proposed path)
Deliver reviewed mathematical proof and counterexamples, precise representations/signatures and resource/termination semantics, concrete follow-on implementation slices and independent review. Do not implement unresolved theory or assert completeness.

## Acceptance and public integration
Specify future Rust/CLI/Python semantics and release compatibility; independently review theorem and exact fixtures before implementation.

## Research
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
