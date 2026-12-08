# MAT-OPT-1301 — Exact constrained extrema on compact polynomial plane curves

v1 | specification_drafted | optimization | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0502, MAT-SOL-1101, MAT-SOL-0802. Owner assigns execution. Extended scope X-146.

## Mathematical contract and implementation algorithm
For f,g∈Q[x,y], g=0 nonempty compact with certified box (prove no feasible outside via CAD or explicit supplied domain box included in problem), solve regular candidate ideal <g, f_x g_y−f_y g_x> and singular <g,g_x,g_y>. For box-constrained problem include boundary x=a,b or y=c,d intersection with g, corners if feasible. Use RUR for zero-dimensional radicalized ideals, retain all real solutions and guards. If critical set positive-dimensional, return partial unless f constant on it proven by ideal membership of f−c or exact CAD range projection; no finite exhaustive claim. Compare f values exactly by selected algebraic arithmetic, retain all ties, compactness assures extrema and Lagrange condition at regular interior; singular candidates included. Empty feasible proven by CAD not candidate absence. degree≤4, candidate≤64, exact algebraic caps.

## Derived acceptance keys and adversarial cases
f=x+y on unit circle min−sqrt2,max sqrt2, matching coordinates; g=x²+y²=0 singular singleton; f=x²+y² on circle constant1 all points, prove ideal membership. Reject omitted boundary or unproved compactness.

## Public operation
optimization.polynomial_curve_extrema (R): objective:MVPoly,constraint:MVPoly,box:Box optional,compactness_certificate optional -> extrema_values,locations_or_sets,coverage_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/curve_extrema.rs (proposed)
- crates/kernel/tests/curve_extrema_opt_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
