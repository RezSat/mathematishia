# MAT-ODE-0305 — Polynomial-exponential forcing by undetermined coefficients

v1 | specification_drafted | ode | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0304. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Operator L(D) with Q coefficients, forcing P(x)e^(ax), a∈Q. Set y_p=e^(ax) x^s Q(x), s=multiplicity of a in characteristic polynomial (0 if not root), deg Q≤deg P. Expand L(D+a) acting on x^s Q, solve coefficient linear system (triangular/nonzero leading shift), verify exact residual. General solution add full homogeneous basis only if certified. Polynomial forcing a=0. No arbitrary trig forcing in initial slice. Degree≤8, order≤4.

## Independently derived public acceptance keys
y''−y=e^x ->x e^x/2; y''=x ->x³/6; y'−2y=3e^(2x) ->3x e^(2x). Reject resonance without x factor and coefficient mismatch.

## Source and ownership
polynomial.rs, exact_matrix.rs, MAT-ODE-0304.
- crates/kernel/src/ode_forcing.rs (proposed new path)
- crates/kernel/tests/ode_forcing_mat_ode_0305.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
