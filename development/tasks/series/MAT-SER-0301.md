# MAT-SER-0301 — Polynomial finite summation by discrete antidifference

v1 | specification_drafted | series | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0102. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
For p(k)∈Q[k], deg<=16, solve G(k+1)−G(k)=p(k) with G(0)=0. Descend residual degree d: subtract coefficient/(d+1)*Δ k^(d+1); add term to G; degree decreases. Inclusive sum m..n=G(n+1)−G(m) for n>=m; empty0 if n<m. Verify polynomial difference identity, endpoints and integer index. Reuse ExactSequence AP/GP prefix rather than duplicate; optional direct finite general sequence enumeration under cap. No hypergeometric nonexistence claims.

## Independently derived public acceptance keys
Σ1..n k²=n(n+1)(2n+1)/6; n=3→14; Σ_−2^2 k=0; empty0. Reject off-by-one, noninteger index, forged G; G arbitrary constant harmless but canonical zero.

## Source and ownership
polynomial.rs ExactSequence bounded prefix and RationalPolynomial.
- crates/kernel/src/finite_sum.rs (proposed new path)
- crates/kernel/tests/finite_sum_mat_ser_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-020: [exact finite sequences and sums](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
