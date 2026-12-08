# MAT-ODE-0308 — Certified local IVP enclosure by Picard bounds

v1 | specification_drafted | ode | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0101. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Scalar polynomial y'=f(t,y), rational initial box y0 and time step h>0. On rectangle T×Y use exact interval evaluation bound M≥sup|f|, L≥sup|∂_y f|. If initial box plus [−hM,hM]⊂Y and hL<1, Picard map contraction on continuous paths; existence/uniqueness per initial value and enclosure. Provide endpoint enclosure y0+h*f(T,Y), refine via interval Picard iterations Y_new=Y∩(Y0+[0,h] f(T,Y)) preserving all trajectories; no claimed high order. Can propagate steps with new validated box; width may grow. Cap steps256, refinements32, explicit time/domain. Verify all bound inequalities, refuse if condition unmet.

## Independently derived public acceptance keys
y'=y,y(0)=1,h=1/10,Y=[4/5,6/5], M=6/5,L=1, endpoint∈[27/25,28/25] from h*[4/5,6/5]. y'=1 ->exact endpoint 1+h; excessive hL rejects. Reject estimated local error as certified.

## Source and ownership
certified interval contract and polynomial derivatives.
- crates/kernel/src/ode_numeric.rs (proposed new path)
- crates/kernel/tests/ode_numeric_mat_ode_0308.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
