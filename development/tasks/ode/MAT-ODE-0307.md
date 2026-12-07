# MAT-ODE-0307 — Formal polynomial-coefficient ordinary-point series solution

v1 | specification_drafted | ode | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0302. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Linear second-order a(x)y''+b(x)y'+c(x)y=d(x), rational polynomial coefficients, center0 with a0≠0. Given y0,y1, equate coefficient x^k; solve a0(k+2)(k+1)y_(k+2) from known lower coefficients. Return jet to N and residual zero through N−2, no convergence radius claim until separate theorem proof. N<=128, degree8. Singular point Frobenius not in scope. Verify initial values and residual exactly.

## Independently derived public acceptance keys
y''+y=0,y0=0,y1=1 ->x−x³/6+x⁵/120; y'= analogue not claimed; x y''+y=0 singular at0 refuse. Reject off-by-one residual or falsely infinite solution.

## Source and ownership
formal series prerequisite.
- crates/kernel/src/ode_series.rs (proposed new path)
- crates/kernel/tests/ode_series_mat_ode_0307.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
