# MAT-STA-0303 — Continuous uniform and exponential distributions with certified tails

v1 | specification_drafted | statistics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0103, MAT-NUM-0202. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Uniform a<b rational: PDF1/(b−a) inside, CDF clipped, quantile a+p(b−a), mean midpoint,var width²/12. Exponential λ>0 rational: PDF λ exp(−λx), CDF0 x<0 else1−exp(−λx), survival exp(−λx), quantile −ln(1−p)/λ p∈[0,1), p=1 +∞; mean1/λ,var1/λ². Exact symbolic exp/log results separate from enclosure; certified numeric range reduction required beyond existing small arguments. Verify support, monotonicity, endpoint conventions and stable survival directly not cancellation. No normal distribution claim.

## Independently derived public acceptance keys
U(2,6) CDF(3)=1/4, median4,var4/3; Exp(2) survival(0)=1, median ln2/2, quantile1=∞. Reject λ≤0, p outside [0,1], false exact decimal.

## Source and ownership
existing certified exp/log specs; no current distribution module claimed.
- crates/kernel/src/continuous_distributions.rs (proposed new path)
- crates/kernel/tests/continuous_distributions_mat_sta_0303.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
