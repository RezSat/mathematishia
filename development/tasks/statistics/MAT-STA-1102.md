# MAT-STA-1102 — Exact ordinary least-squares inference with rank and model checks

v1 | specification_drafted | statistics | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0402, MAT-STA-0601, MAT-LIN-1101. Owner assigns execution. Extended scope X-093.

## Mathematical contract and implementation algorithm
For full-rank rational design X n×p,n>p, response y, exact β solve, e=y−Xβ, SSE=e^Te, σhat²=SSE/(n−p). Covariance estimate σhat²(X^TX)^−1 exact; for contrast c, variance c^T cov c, t=(c^Tβ−θ0)/sqrt(var) with exact symbolic radical and certified interval; df n−p. Under declared normal iid homoscedastic errors and fixed design, use t tails/quantiles; if SSE=0 or contrast variance0 report degenerate inference, not automatic significance. For nested full-rank models verify column inclusion X0⊂X1, F=((SSE0−SSE1)/(p1−p0))/(SSE1/(n−p1)); exact nonnegative difference; F tail under model. Prediction for new row x*: mean variance x*cov x*, individual variance add σhat², distinguish intervals. Backend df caps may yield exact stats with p unsupported. n≤256,p≤8.

## Derived acceptance keys and adversarial cases
X intercept+ x=(0,1,2),y=(1,2,2): β=(7/6,1/2),SSE1/6,df1; slope variance1/12,t for slope0=√3. Perfect fit SSE0 degenerate. Reject rank deficient or no model assumption.

## Public operation
statistics.ols_inference (R): design:Mat,response:Vec,contrast:Vec,null:Q,model:S,width:Q -> coefficients,covariance,statistic,df,p_or_unsupported. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/ols_inference.rs (proposed)
- crates/kernel/tests/ols_inference_sta_1102.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-028: [numerical least squares and stability](../../research/12_LINEAR_ALGEBRA.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
