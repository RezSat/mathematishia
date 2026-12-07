# MAT-ODE-0304 — Constant-coefficient linear homogeneous ODE and IVP basis

v1 | specification_drafted | ode | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0201, MAT-LIN-0101. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
For scalar order n<=4, real rational characteristic polynomial with complete real roots r,m (complex conjugates deferred until complex roots certified), basis x^j e^(rx), j=0..m−1. Verify each annihilated by operator via shifted derivative (D−r)^{j+1}; independence via standard fundamental theorem/Wronskian, review proof. Solve initial derivative system at x0=0 with exact algebraic arithmetic or symbolic coefficients, require rank n. For first-order system diagonalizable rational A, basis V exp(Λt) V^-1; otherwise unsupported. No partial roots promoted full basis.

## Independently derived public acceptance keys
y''−3y'+2y=0 -> C1 e^x+C2 e^(2x); y''−2y'+y=0 ->(C1+C2x)e^x; y(0)=1,y'(0)=0 first ->2e^x−e^(2x). Reject missing repeated mode or incomplete roots.

## Source and ownership
existing MAT-ODE-0101 constant coefficient first order; characteristic polynomial task.
- crates/kernel/src/linear_ode.rs (proposed new path)
- crates/kernel/tests/linear_ode_mat_ode_0304.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-068: [characteristic polynomials, eigenspaces and matrix functions](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
