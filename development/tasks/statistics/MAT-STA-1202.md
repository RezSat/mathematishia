# MAT-STA-1202 — Certified penalized Poisson regression with convexity bounds

v1 | specification_drafted | statistics | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0704, MAT-OPT-0801, MAT-NUM-0901. Owner assigns execution. Extended scope X-121.

## Mathematical contract and implementation algorithm
Counts y_i nonnegative integers, X rational, λ>0 penalty all β. Negative log likelihood up to constant F=Σ(e^{z_i}−y_i z_i)+λ||β||²/2; gradient X^T(e^z−y)+λβ, Hessian X^T diag(e^z) X+λI. Strong convexity global. Bound optimum norm using F(β)≥Σ m(y_i)+λ||β||²/2, m(y)=y−y ln y for y>0, m(0)=0 inf; F(0)=n. Compute certified rational conservative box B. Candidate gradient/Newton damped with interval objective decrease, exponent limits explicit. Independently certify gradient norm G, distance≤G/λ and objective gap≤G²/(2λ). Report penalized estimates not ordinary MLE p-values, exposure/offset separate. n≤128,p≤4, iter≤512, no exp overflow fallback.

## Derived acceptance keys and adversarial cases
Intercept-only y=(1,1),λ1 optimumβ0 exactly (gradient0). y=(0,0) optimum negative finite with penalty; unpenalized may no finite MLE. Reject negative counts or λ0, gradient enclosure not achieved.

## Public operation
statistics.poisson_regression (R): design:Mat,counts:[Z],penalty:Q,width:Q -> candidate,gradient_and_global_error_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/poisson_regression.rs (proposed)
- crates/kernel/tests/poisson_regression_sta_1202.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
