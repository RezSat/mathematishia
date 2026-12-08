# MAT-ODE-0306 — Variation of parameters and linear boundary-value classification

v1 | specification_drafted | ode | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0304. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Second-order normalized y''+p y'+q y=g on connected interval with known fundamental pair y1,y2 and W=y1 y2'−y1' y2≠0 verified. u1'=−y2 g/W,u2'=y1 g/W, particular u1 y1+u2 y2, primitive may remain formal definite integrals with proof. For two linear boundary constraints at rational endpoints, solve coefficient system; only exact evaluable coefficients initially (polynomial basis or explicitly certified constants), classify unique/affine/none by exact matrix certificates. No nonlinear BVP or numeric rank guessing.

## Independently derived public acceptance keys
y''=1 with basis1,x gives particular x²/2; y(0)=0,y(1)=0 ->(x²−x)/2. y''=0,y(0)=0,y(0)=1 infeasible; duplicate same boundary gives free direction. Reject zero W, nonindependent pair.

## Source and ownership
existing exact matrix and derivative kernels; new ODE result type.
- crates/kernel/src/ode_bvp.rs (proposed new path)
- crates/kernel/tests/ode_bvp_mat_ode_0306.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
