# MAT-SOL-0305 — Triangular zero-dimensional polynomial systems

v1 | specification_drafted | equations | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0207, MAT-ALG-0203. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Admit two variables x,y and verified reduced lex basis containing univariate g(y) and x−h(y), remaining generators checked after substitution. If unit ideal empty; if no such triangular form unsupported, not no solutions. Isolate real g roots, x=h(y) as exact selected-root arithmetic or expression tied to y; evaluate substituted residual polynomials at each root. Verify ideal equality, every g root considered, all original guard constraints; no other real solutions since x fixed. Scope degree<=8, output<=8, no general CAD or positive-dimensional decomposition.

## Independently derived public acceptance keys
I=<x−y,y²−2> gives (±sqrt2,±sqrt2) matching signs; I=<x−y,y²+1> empty R; I=<1> empty; I=<xy> unsupported. Reject lost branch or pairing opposite signs.

## Source and ownership
groebner.rs verified ideal certificates; no general nonlinear system route claimed.
- crates/kernel/src/triangular_system.rs (proposed new path)
- crates/kernel/tests/triangular_system_mat_sol_0305.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-008: [Buchberger and ideal certificates](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-054: [scalable Gröbner bases, F4/F5/FGLM and ideal certificates](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
