# MAT-SOL-0303 — Parameter strata for linear and quadratic equations

v1 | specification_drafted | equations | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SEM-0203. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Coefficients a(t),b(t),c(t) rational polynomials degree<=4; one real parameter t. Produce guarded disjoint cases: a≠0 and Δ=b²−4ac >0 two distinct roots (−b±sqrtΔ)/(2a); Δ=0 one; Δ<0 empty R; a=0,b≠0 linear; a=b=0,c=0 all R, otherwise empty. Use sign cell proof to remove impossible cases if certified, otherwise retain symbolic predicates. No universal parameter simplification. Verify partition exhaustiveness, conditional derivation and source guards on coefficient expressions. Complex route separate. Bound 6 branches, coefficient degree8.

## Independently derived public acceptance keys
t x²−1=0: t>0 ±1/sqrt(t); t<=0 none. t x=0: t=0 all, otherwise x=0. (t−1)x²+2x+1 at t=1 linear x=−1/2. Reject dividing by symbolic zero, conflating multiplicity and number of roots.

## Source and ownership
solve_linear.rs/quadratic.rs existing numeric coefficient paths; proposed parameter representation.
- crates/kernel/src/parameter_equations.rs (proposed new path)
- crates/kernel/tests/parameter_equations_mat_sol_0303.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-046: [bounded assumption reasoning and logical certificates](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
