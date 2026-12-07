# MAT-SER-0303 — Certified positive series convergence and tail bounds

v1 | specification_drafted | series | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0101. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Bounded families p-series Σ n^-p integer p≥1 from n≥1 (p=1 divergent by dyadic blocks, p>1 integral test tail after N between (N+1)^(1−p)/(p−1) and N^(1−p)/(p−1)); alternating decreasing n^-p p≥1 tail between0 and next signed term; absolute convergence iff p>1. Geometric already MAT-SER-0103. Ratio test accept only exact eventual inequality |a_(n+1)/a_n|≤q<1 with proved all n≥N (rational polynomial sign certificate); tail ≤|a_N|/(1−q) from N. No finite sampling proof or general convergence decision. N<=4096 for sums; exact bounds may refuse requested width.

## Independently derived public acceptance keys
p=2,N=10 tail∈[1/11,1/10]; harmonic divergent; alternating harmonic conditionally convergent, after 4 terms next term +1/5; q=1 inconclusive not divergent by ratio alone. Reject wrong tail indexing.

## Source and ownership
series research ALG-021/064; no general engine established.
- crates/kernel/src/series_convergence.rs (proposed new path)
- crates/kernel/tests/series_convergence_mat_ser_0303.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
