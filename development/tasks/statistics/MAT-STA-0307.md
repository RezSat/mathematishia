# MAT-STA-0307 — Deterministic statistical visualization data

v1 | specification_drafted | statistics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0103. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Exact histogram with supplied increasing rational edges, bins [e_i,e_(i+1)) except last closed; counts plus under/overflow and missing count, density count/(n_in*width) explicit normalization. Boxplot define quartile convention linear interpolation index (n−1)p, median, IQR, fences Q1−1.5IQR,Q3+1.5IQR, whiskers extreme observed within fences, outliers separately. Return structured data not UI, preserve sample metadata, no implied normality. n≤4096, bins≤128.

## Independently derived public acceptance keys
[0,1,2] edges[0,1,2] counts1,2; [1,2,3,4] Q1=7/4,Q3=13/4,IQR3/2. Reject unsorted duplicate edges, zero in-range density, ambiguous quartile convention.

## Source and ownership
structured outputs and descriptive statistics prerequisite.
- crates/kernel/src/statistical_plot.rs (proposed new path)
- crates/kernel/tests/statistical_plot_mat_sta_0307.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-032: [stable moments, regression, inference contracts](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
