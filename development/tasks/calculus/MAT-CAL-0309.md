# MAT-CAL-0309 — Hermite rational reduction over Q

v1 | specification_drafted | calculus | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0211, MAT-CAL-0001. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Write rational N/D polynomial part plus proper fraction; square-free decomposition D=∏q_i^i. Obtain coprime partial fractions by Bezout CRT. For term A/q^m,m>1 choose B modulo q from A≡−(m−1)B q' mod q using inverse q' mod square-free q. Then A/q^m = (B/q^(m−1))' + C/q^(m−1) where C=[A−B'q+(m−1)Bq']/q exact. Repeat decreasing power. Return rational derivative part R and square-free residual S, verify exact N/D=R'+S and denominator square-free, original holes retained. No promise residual elementary real formula. Degree<=16, powers<=8, bounded exact work. Use polynomial extended gcd existing.

## Independently derived public acceptance keys
1/(x−1)^3 derivative −1/[2(x−1)^2], residual0; 1/(x²+1)^2 = derivative x/[2(x²+1)] +1/[2(x²+1)]; reject non-squarefree q, incorrect derivative, lost pole. Verify recomposition.

## Source and ownership
elementary_integration/partial_fractions.rs supports bounded existing poles; square_free.rs and extended_gcd.rs reuse.
- crates/kernel/src/hermite_reduction.rs (proposed new path)
- crates/kernel/tests/hermite_reduction_mat_cal_0309.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-016: [partial fractions and Hermite reduction (priority #152)](../../research/08_CALCULUS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-056: [Hermite reduction over characteristic-zero rational functions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
