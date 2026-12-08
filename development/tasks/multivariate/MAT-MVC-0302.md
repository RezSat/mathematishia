# MAT-MVC-0302 — Multivariate limit certificates via polynomial degree bounds

v1 | specification_drafted | multivariate | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0101. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
At rational point shift coordinates h. Polynomial continuity exact. For rational N/D at 0, bounded sufficient proof: D leading homogeneous form definite lower bound c||h||^d on punctured ball, supplied via explicit sum-of-squares or diagonal even powers; bound higher terms by coefficient L1 times r^(d+1) on ||h||<=r<=1, choose r so denominator >=c/2 r_h^d; if numerator after subtracting candidate L D has order>d, ratio→0. Alternative nonexistence via two explicit rational polynomial paths with differing checked one-dimensional limits. No conclusion from finite matching paths. Limit scope n<=3, degree<=8; proof must justify lower bound, otherwise unknown.

## Independently derived public acceptance keys
x²y/(x²+y²)→0 by |x²y|≤r³ and denom r²; xy/(x²+y²) no limit paths y=x and y=0; x²/(x²+y²) no limit. Reject path-only existence, degenerate denominator.

## Source and ownership
limits.rs single-variable; multivariate polynomial representation existing.
- crates/kernel/src/multivariate_limits.rs (proposed new path)
- crates/kernel/tests/multivariate_limits_mat_mvc_0302.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-014: [rational limits and shifted standard limits](../../research/08_CALCULUS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
