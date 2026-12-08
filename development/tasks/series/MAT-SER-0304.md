# MAT-SER-0304 — Rational generating functions for constant recurrences

v1 | specification_drafted | series | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0102, MAT-SER-0302. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
For a_n=Σ_{j=1}^r c_j a_(n−j), n≥r, A(z)=Σ a_n z^n, Q(z)=1−Σ c_j z^j; numerator coefficient n<r = a_n−Σ_{j≤n}c_j a_(n−j), higher zero. Verify initial and recurrence coefficient identities; formal generating function separate from analytic convergence. Unilateral Z transform A(1/z) with ROC not asserted except geometric family via |z|>|r|. Inverse formal via series division. Order<=8, prefix<=128.

## Independently derived public acceptance keys
Fibonacci a0=0,a1=1 gives z/(1−z−z²); a_n=2^n ->1/(1−2z), Z=z/(z−2), ROC |z|>2. Reject incorrect numerator initial, zero constant denominator, formal ROC conflation.

## Source and ownership
MAT-SER-0102 and RationalPolynomial reuse.
- crates/kernel/src/generating_functions.rs (proposed new path)
- crates/kernel/tests/generating_functions_mat_ser_0304.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-020: [exact finite sequences and sums](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
