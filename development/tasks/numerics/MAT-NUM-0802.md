# MAT-NUM-0802 — Certified multivariate root existence and uniqueness by contraction boxes

v1 | specification_drafted | numerics | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0501, MAT-MVC-0301, MAT-LIN-0301. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-013.

## Mathematical contract and implementation algorithm
For F: R^n→R^n polynomial, n<=4, rational box X, center x0∈X, nonsingular rational approximate inverse R (verify det!=0). Define G(x)=x−R F(x), derivative I−R J_F(x). Compute interval matrix over X, q=max row sum sup absolute entries; require q<1. Compute interval image enclosure K=x0−R F(x0)+(I−R J_F(X))(X−x0) by mean-value integral on convex box (interval matrix product conservative). If K⊂X (closed), Banach fixed point on complete X gives unique fixed point, equivalent F=0 because R invertible. Refine X←X∩K, retaining existence; if intersection empty and no prior existence, excludes roots in X (any root is fixed point and lies K); if q not <1 but K disjoint still exclusion valid. Return root box and exact proof or unknown; no global all-roots claim. R chosen by exact inverse J(x0) if nonsingular, otherwise supplied checked R. Bound degree≤4, boxes≤512, refinements≤64, verify matrix interval bounds and actual inclusion, no approximate Jacobian alone.

## Derived acceptance keys, adversarial and boundary cases
F(x,y)=(x−1,y−2), R=I, K={(1,2)}, q0 in any containing box. F=(x²−2,y−1), box x[7/5,3/2],y[0,2], x0=29/20, R diag(10/29,1), q<=1/29? derivative2x times10/29 range28/29..30/29, yes. K x center−R*(41/400? x0²−2=841/400−800/400=41/400)=29/20−41/1160=1641/1160≈1.41466 ±1/580 fits. Reject singular R, q≥1, false inclusion.

## Source and exclusive proposed ownership
Multivariate interval evaluation and exact matrix inverse; concrete Banach sufficient test, not generic nonlinear solver.
- crates/kernel/src/interval_krawczyk.rs (proposed path)
- crates/kernel/tests/interval_krawczyk_mat_num_0802.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-038: [root finding and certified uniqueness](../../research/17_NUMERICAL_METHODS.md)
- ALG-061: [numerical root-finding with existence, uniqueness and completeness](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
