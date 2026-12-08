# MAT-TRN-0302 — Inverse unilateral Laplace for repeated rational real poles

v1 | specification_drafted | transforms | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRN-0101, MAT-CAL-0309. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Admit strictly proper rational F(s) with completely verified decomposition Σ c/(s−a)^k, a rational real, k<=8. Inverse on t≥0 Σ c t^(k−1)e^(at)/(k−1)!; ROC Re s>max a for nonzero terms. Verify forward integral via integer Gamma and exact partial fraction recomposition. Polynomial part corresponds distributions, unsupported; complex poles future sine/cosine pairing. Zero F ->0 ROC all. No bilateral/inverse Fourier confusion.

## Independently derived public acceptance keys
1/(s−2)^3 ->t²e^(2t)/2; 1/[s(s+1)] ->1−e^(−t), ROC Re s>0; s/(s+1) unsupported polynomial part. Reject wrong factorial or missing repeated term.

## Source and ownership
existing MAT-TRN-0101 forward transform; partial fraction tasks.
- crates/kernel/src/inverse_laplace.rs (proposed new path)
- crates/kernel/tests/inverse_laplace_mat_trn_0302.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-022: [transform contracts](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
