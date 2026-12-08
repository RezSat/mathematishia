# MAT-STA-0305 — Exact covariance, correlation and one-way ANOVA decomposition

v1 | specification_drafted | statistics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0103, MAT-STA-0104. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Paired rational data n≥2; centered sums Sxx,Syy,Sxy exact; sample covariance Sxy/(n−1), Pearson r=Sxy/sqrt(SxxSyy) if both positive, otherwise undefined. One-way ANOVA groups nonempty, k≥2,N>k: grand mean; SS_B=Σ n_i(mean_i−grand)^2, SS_W=Σ within squared residual, SS_T=SS_B+SS_W, df k−1,N−k; F=(SS_B/(k−1))/(SS_W/(N−k)) if SS_W>0; degenerate zero variance explicit diagnostic, not automatic significance. Tail p-value only after distribution proof and model assumptions. Verify decomposition and exact arithmetic, cap N4096,k64.

## Independently derived public acceptance keys
pairs (1,2),(2,4),(3,6): r=1,cov=2; groups [1,2],[3,4]: grand2.5,SSB4,SSW1,F8,df(1,2). Constant vector r undefined. Reject unequal lengths or zero df.

## Source and ownership
existing descriptive mean/variance and regression tasks.
- crates/kernel/src/statistical_moments.rs (proposed new path)
- crates/kernel/tests/statistical_moments_mat_sta_0305.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
