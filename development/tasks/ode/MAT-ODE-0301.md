# MAT-ODE-0301 — Separable polynomial ODE equilibria and implicit solution branches

v1 | specification_drafted | ode | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0309. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
y'=g(x)h(y) with rational polynomial g,h degree<=4. First solve h(y)=0 and include constant equilibria. On connected y interval avoiding roots, implicit H(y)=G(x)+C with H'=1/h, G'=g; require derivative certificates and chosen interval. If IVP equilibrium, polynomial h locally Lipschitz ensures unique constant; else C=H(y0)−G(x0), local existence and uniqueness, maximal interval not inferred. If H primitive unresolved return implicit integral with partial status, no closed-form guarantee. No crossing equilibrium via division. Cap roots<=4, degree4.

## Independently derived public acceptance keys
y'=xy -> y=C exp(x²/2), including0; y'=y² -> −1/y=x+C and equilibrium0, y(0)=1 ->1/(1−x) local x<1; reject lost equilibrium, branch crossing.

## Source and ownership
no dedicated ODE module established; integration kernels reuse.
- crates/kernel/src/separable_ode.rs (proposed new path)
- crates/kernel/tests/separable_ode_mat_ode_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-024: [separable and first-order linear ODEs](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
