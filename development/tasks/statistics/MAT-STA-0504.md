# MAT-STA-0504 — Exact empirical quantiles and weighted descriptive statistics

v1 | specification_drafted | statistics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0103, MAT-STA-0307. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Finite rational data with nonnegative rational weights, W>0. Weighted mean Σw x/W, population variance Σw(x−μ)²/W. Distinguish frequency weights integer replicate sample variance denominator W−1 vs reliability weight variance adjustment W−Σw²/W (review model; do not mix). Unweighted quantile explicit type7 linear interpolation h=(n−1)p, sorted values, floor index, endpoint conventions. Weighted quantile inverse empirical CDF min x with cumulative weight≥pW, p0 min positive-weight value, zeros ignored. Missing data policy explicit reject or provided mask, no imputation. n≤4096, exact sums.

## Coordinator-derived public acceptance keys
values1,3 weights1,3 mean5/2,var3/4; [1,2,3,4] median5/2,Q1=7/4; weighted q=.5 gives3. Reject all zero weights, invalid p and silent sample/population switch.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/descriptive_extended.rs (proposed path)
- crates/kernel/tests/descriptive_extended_mat_sta_0504.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
