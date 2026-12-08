# MAT-ODE-0303 — Bernoulli and homogeneous first-order substitutions

v1 | specification_drafted | ode | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0301, MAT-ODE-0101. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Bernoulli y'+p(x)y=q(x)y^n integer n 2..4, restrict y≠0; v=y^(1−n), v'+(1−n)p v=(1−n)q. Include y=0 equilibrium when equation defined; v inversion branch sign/parity explicit, restrict v nonzero and real. Homogeneous y'=F(y/x) rational F, x≠0: y=xv, xv'=F(v)−v, split constant v roots then separate. Verify transformation derivative and reconstructed solution using original equation; general variable coefficient linear integrals may remain implicit. No divide through equilibrium or extend across x=0.

## Independently derived public acceptance keys
y'+y=y²: v=1/y, v'−v=−1, v=1+C e^x, y=1/(1+C e^x), plus y=0. y'=y/x -> y=Cx on x≠0; x=0 not restored. Reject wrong exponent or lost branch.

## Source and ownership
reuse existing first-order linear spec and separable spec.
- crates/kernel/src/ode_substitution.rs (proposed new path)
- crates/kernel/tests/ode_substitution_mat_ode_0303.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-024: [separable and first-order linear ODEs](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
