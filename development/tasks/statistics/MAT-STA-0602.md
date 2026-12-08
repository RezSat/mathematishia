# MAT-STA-0602 — Exact one- and two-sample inference with model-qualified tail routing

v1 | specification_drafted | statistics | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0601, MAT-STA-0501, MAT-STA-0305. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

For paired samples reduce to differences d_i; one-sample t=(mean−μ0)/(s/√n), df n−1, require n≥2, s²>0, stated iid normal differences. Two independent normal samples with equal variance assumption: pooled s_p²=((n1−1)s1²+(n2−1)s2²)/(n1+n2−2), t=(mean1−mean2−Δ0)/sqrt(s_p²(1/n1+1/n2)), df=n1+n2−2. Welch unequal variance: SE²=s1²/n1+s2²/n2, df=(SE²)²/[(s1²/n1)²/(n1−1)+(s2²/n2)²/(n2−1)], positive rational df; if df noninteger and tail engine not admitted, return statistic and df with p/CI unsupported, never round df. CI via critical quantile and exact symbolic SE, certified interval arithmetic. Null/alternative explicit; one-sided p appropriate CDF or survival, two-sided2min; decision only if p enclosure separated from α, equality exact if proved. Model declaration not inference from data. n≤4096 but df backend cap, output unsupported tails beyond. Degenerate zero variance explicit.

## Acceptance fixtures and failure tests

paired differences [1,2,3]: mean2,s²1,t=2sqrt3 for μ0=0,df2. Groups [1,2,3],[2,3,4], pooled s²1,t=−sqrt(3/2),df4. Same means yields t0,p1; Welch s1²=1,n1=3,s2²=4,n2=3 ->df50/17? calculate (5/3)^2 / [(1/3)^2/2+(4/3)^2/2]=25/9/(17/18)=50/17. Reject rounding df, unpaired data treated paired, one-sided direction.

## Source and ownership

Exact descriptive moments and regression; no inference claims without model assumptions.
- crates/kernel/src/sample_inference.rs (proposed path)
- crates/kernel/tests/sample_inference_mat_sta_0602.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
