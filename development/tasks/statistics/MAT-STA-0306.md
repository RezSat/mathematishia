# MAT-STA-0306 — Model-qualified confidence intervals and hypothesis tests

v1 | specification_drafted | statistics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0304, MAT-STA-0305. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
One-sample mean normal model: known σ>0 z interval xbar±z_(1−α/2)σ/sqrt n, two-sided p=2 survival(|z|); unknown σ use t df n−1, sample s>0 and n≥2 under iid normality. Explicit model declaration (not inferred), α∈(0,1), null mean, alternative sidedness; test statistic exact symbolic or certified enclosure, reject iff p≤α only when comparison certified; borderline unresolved. Report estimate, CI, assumptions, p-value bounds and avoid probability null true. ANOVA F test separate using prior SS and declared iid equal variance normal errors. Cap data4096; no multiple comparisons or causal claims.

## Independently derived public acceptance keys
known σ=2,n=4,xbar=5,μ0=5 z0,p1; CI center5 width from quantile. n=1 unknown variance invalid; α=0 invalid; zero sample variance degenerate. Reject one-sided p doubled or claiming CI posterior probability.

## Source and ownership
MAT-STA-0304 distribution tails research gate.
- crates/kernel/src/inference.rs (proposed new path)
- crates/kernel/tests/inference_mat_sta_0306.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
