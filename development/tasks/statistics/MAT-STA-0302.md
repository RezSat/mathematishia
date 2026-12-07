# MAT-STA-0302 — Hypergeometric and finite combinatorial counts

v1 | specification_drafted | statistics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0101. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Exact permutations nPr=n!/(n−r)! for 0≤r≤n; combinations reuse binomial. Hypergeometric N≥1,0≤K≤N,0≤n≤N, PMF C(K,k)C(N−K,n−k)/C(N,n) on max(0,n−N+K)≤k≤min(n,K), else0 for integer k. CDF sum; quantile min supported k with CDF≥q, q∈(0,1] (q=0 explicit min convention). Mean nK/N; variance n p(1−p)(N−n)/(N−1) for N>1, N=1 deterministic0. Verify normalization by Vandermonde identity/exact sum, nonnegative, quantile neighboring values. N≤512, no floating factorial.

## Independently derived public acceptance keys
N=5,K=2,n=2 probabilities k0=3/10,k1=6/10,k2=1/10, mean4/5,var9/25; 5P2=20; n=0 degenerate. Reject k fractional, invalid population, wrong finite correction.

## Source and ownership
MAT-STA-0101 factorial/binomial existing spec.
- crates/kernel/src/discrete_distribution.rs (proposed new path)
- crates/kernel/tests/discrete_distribution_mat_sta_0302.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
