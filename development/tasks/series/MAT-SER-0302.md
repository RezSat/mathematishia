# MAT-SER-0302 — Formal truncated power series multiplication, inversion and composition

v1 | specification_drafted | series | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Store Q coefficients length N+1 and explicit truncation order, not analytic convergence. Product convolution mod x^(N+1); reciprocal if a0≠0: b0=1/a0,b_n=−Σ_{k=1}^n a_k b_(n−k)/a0. Composition A(B) requires B0=0 unless A finite polynomial; Horner truncated. Formal derivative reduces guaranteed order by1, integral raises1 with specified constant; no lost order. Verify exact coefficient identities and context. N<=128, O(N²) multiplication, composition O(N³), cumulative work cap.

## Independently derived public acceptance keys
(1−x)^−1 all coefficients1; (1+x)(1−x+x²)≡1 mod x³; compose 1+x+x² with x² gives1+x²+x⁴. Reject zero constant reciprocal, unknown tails treated as zero outside precision.

## Source and ownership
RationalPolynomial exact arithmetic; MAT-SER-0101 finite Taylor coefficients.
- crates/kernel/src/formal_series.rs (proposed new path)
- crates/kernel/tests/formal_series_mat_ser_0302.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
