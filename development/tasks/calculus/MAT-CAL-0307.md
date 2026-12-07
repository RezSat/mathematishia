# MAT-CAL-0307 — Integer powers of sine and cosine via finite reduction

v1 | specification_drafted | calculus | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRI-0301. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Scope sin^m x cos^n x, m,n nonnegative integers<=16. If n odd save cos x dx, replace cos^(n−1)=(1−sin²)^((n−1)/2), integrate polynomial in u=sin x; if m odd analog u=cos x, negative sign. Both even expand by power reduction sin²=(1−cos2x)/2, cos²=(1+cos2x)/2, alternatively Fourier exponential Laurent polynomial with rational Gaussian coefficients, integrate finite frequencies and constant term; choose one reviewed path, verify identities and derivative. For n=0,m even use recurrence I_m=−sin^(m−1)x cos x/m+(m−1)I_(m−2)/m; base I0=x. Limit terms<=512, no negative powers or arbitrary trig substitution.

## Independently derived public acceptance keys
∫sin³x cos x=sin⁴x/4; ∫sin x cos²x=−cos³x/3; ∫sin²x=x/2−sin2x/4; m=n=0 ->x. Reject negative exponents, missing constant frequency, wrong signs.

## Source and ownership
trigonometry.rs, elementary_integration.rs; new power integrals only.
- crates/kernel/src/trig_integrals.rs (proposed new path)
- crates/kernel/tests/trig_integrals_mat_cal_0307.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-012: [trigonometric identity verification](../../research/07_TRIGONOMETRY.md)
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
