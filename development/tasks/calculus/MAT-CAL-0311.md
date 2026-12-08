# MAT-CAL-0311 — Definite and improper rational integration with pole detection

v1 | specification_drafted | calculus | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0309, MAT-ALG-0201. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Given rational integrand, finite rational endpoints or explicit ±∞, isolate original excluded/pole roots and partition into connected components. Distinguish removable holes vs nonintegrable poles via cancellation and local Laurent order. For true rational real pole order>=1 with nonzero leading coefficient, corresponding one-sided improper integral diverges (log or power); no cancellation across pole as ordinary integral. At infinity proper rational degree gap>=2 absolutely convergent, gap<=1 diverges except zero; evaluate supported primitives with exact endpoint/limit certificates, otherwise return convergence status and unresolved value. Finite removable holes fill by limit for integral only; retain function domain separately. Reverse limits sign; same bounds zero only after defined convention. No principal value unless distinct API. Degree<=16.

## Independently derived public acceptance keys
∫_−1^1 1/x dx divergent (PV0 not ordinary); ∫_0^1 x/x dx=1 as improper at removable 0; ∫_1^∞ x^-2 dx=1; ∫_1^∞ 1/x divergent; pole at endpoint must check. Reject cancellation of opposite infinities.

## Source and ownership
integration.rs exact polynomial definite route; limits.rs and rational_function.rs existing.
- crates/kernel/src/definite_rational.rs (proposed new path)
- crates/kernel/tests/definite_rational_mat_cal_0311.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-014: [rational limits and shifted standard limits](../../research/08_CALCULUS.md)
- ALG-016: [partial fractions and Hermite reduction (priority #152)](../../research/08_CALCULUS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
