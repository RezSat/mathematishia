# MAT-ODE-0302 — Exact differential equations from polynomial potentials

v1 | specification_drafted | ode | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-MVC-0301. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
For M(x,y)dx+N(x,y)dy=0 polynomial Q on R², test M_y=N_x exact. Integrate M in x (zero x-independent constant) -> P; R=N−P_y must depend only y, integrate -> Q; potential F=P+Q. Level F=C describes integral curves, local graph y(x) only where F_y≠0; IVP sets C. Verify both partials, original equation, no global graph claim. For nonexact return NotExact, not unsolvable. Degree<=8.

## Independently derived public acceptance keys
M=2xy+1,N=x²+2y ->F=x²y+x+y²; at(0,1) C=1; M=y,N=0 nonexact. Reject omitted y-only term or claiming graph at singular gradient.

## Source and ownership
multivariate_polynomial.rs exact derivatives/integration planned.
- crates/kernel/src/exact_ode.rs (proposed new path)
- crates/kernel/tests/exact_ode_mat_ode_0302.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-024: [separable and first-order linear ODEs](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
