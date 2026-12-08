# MAT-OPT-1201 — Certified convex box-constrained minimization via projected gradients

v1 | specification_drafted | optimization | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-OPT-0801, MAT-NUM-0901. Owner assigns execution. Extended scope X-106.

## Mathematical contract and implementation algorithm
Minimize differentiable μ-strongly convex polynomial on closed rational box B, verified Hessian lower μ>0 on box and upper L via interval or coefficient certificate. Candidate iteration x+=project_B(x−grad/L) (exact or rounded with checked feasible projection); convergence theory not required for acceptance. At feasible x, lower bound by strong convexity: min over y∈B [f(x)+g·(y−x)+μ||y−x||²/2], coordinate-wise minimize y_i=clamp(x_i−g_i/μ, B_i); exact for polynomial rational x,g. Thus gap ≤f(x)−lower, distance≤sqrt(2 gap/μ) using constrained optimum first-order inequality. If gradient interval use conservative support bound from coordinate ranges or exact gradient in polynomial slice. KKT optimum if projected point equals x and proof, even boundary gradient nonzero. Cap n≤8, iterations512, bits; report rigorous gap if precision not achieved.

## Derived acceptance keys and adversarial cases
f=(x−2)² on[0,1], optimum1, gradient−2 but projected point1, gap0; f=x² on[-1,1] optimum0. Reject applying unconstrained gradient norm as necessary boundary stop.

## Public operation
optimization.convex_box_min (Q|R): objective:MVPoly,box:Box,initial:Vec,tolerance:Q,strong_convexity_certificate -> candidate,lower_upper_gap,distance_bound. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/projected_gradient.rs (proposed)
- crates/kernel/tests/projected_gradient_opt_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
