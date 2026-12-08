# MAT-CAL-0303 — Repeated and implicit differentiation with guarded derivatives

v1 | specification_drafted | calculus | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0101. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Repeated checked derivative through order<=8, preserving guards and requiring each stage differentiable on claimed open domain. For F(x,y)=0 polynomial, at regular point F_y≠0 use implicit derivative −F_x/F_y; no claim single global graph. For parametric x(t),y(t) polynomial, dy/dx=y'/x' where x'≠0; second derivative (d/dt(y'/x'))/x'. Log differentiation for positive real f with checked ln f derivative: f'=f*(ln f)' on f>0 only, product of powers with explicit branches. Verify chain and quotient identities with source restrictions, not mere pretty expression. Degree<=16, nodes<=4096.

## Independently derived public acceptance keys
d³ x^5=60x²; circle x²+y²=1 gives −x/y where y≠0; x=t²,y=t³ gives 3t/2, second 3/(4t); x^x for x>0 derivative x^x(ln x+1). Reject vertical tangent as finite derivative.

## Source and ownership
differentiate_expr.rs, multivariate_derivation.rs; existing checked rule APIs.
- crates/kernel/src/higher_derivatives.rs (proposed new path)
- crates/kernel/tests/higher_derivatives_mat_cal_0303.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-018: [multivariate derivatives and stationary-point classification](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
