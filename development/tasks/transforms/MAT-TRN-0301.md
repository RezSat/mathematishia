# MAT-TRN-0301 — Fourier coefficients of finite trigonometric polynomials

v1 | specification_drafted | transforms | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0307. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
2π periodic finite trigonometric polynomial a0/2+Σ(a_n cos nx+b_n sin nx). Use exact orthogonality ∫sin m sin n=πδ, cos similarly, cross0, constant integral2π; canonical coefficients by finite Laurent convolution if products. Distinguish complex coefficients c_n=(a_n−i b_n)/2,c_−n conjugate. No continuous Fourier transform of periodic function as ordinary integrable function (distributional delta outside scope). Separate continuous transform of Gaussian requires theorem review in follow-on. Cap frequency32, coefficients Q, exact. Verify reconstruction via orthogonality/identity.

## Independently derived public acceptance keys
3+2cos x−sin2x =>a0=6,a1=2,b2=−1; cos²x =>a0=1,a2=1/2; constant Fourier transform on R not ordinary L1. Reject wrong normalization/sign.

## Source and ownership
trigonometry.rs and trig identity tasks.
- crates/kernel/src/fourier_polynomial.rs (proposed new path)
- crates/kernel/tests/fourier_polynomial_mat_trn_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-022: [transform contracts](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-012: [trigonometric identity verification](../../research/07_TRIGONOMETRY.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
