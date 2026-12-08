# MAT-SOL-0301 — Complete real guarded rational equation roots

v1 | specification_drafted | equations | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0201, MAT-ALG-0203, MAT-SEM-0202. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Admit rational univariate equation N/D=0 with source guard list of nonzero rational polynomials. Retain all original denominators; zero numerator returns R minus excluded roots; nonzero constant empty; otherwise isolate N with multiplicities, test every guard at each root exactly. Return ordered selected roots, excluded candidates with witness, or set for zero case. Verify all N roots covered and all exclusions checked. Do not assume cancellation restores holes or real roots exhaust C. Degree each<=8,total<=32, root/cell cap64. Existing rational equation and partial polynomial routes preserved.

## Independently derived public acceptance keys
(x²−2)/(x−1)=0 => ±sqrt2; (x²−1)/(x−1)=0 =>−1; 0/x=0 =>R\{0}; x²+1=0 empty R. Reject omitted root, canceled hole, wrong field, guard unknown, cap refusal.

## Source and ownership
rational_equation.rs, rational_expression.rs, polynomial_solution_set.rs and inequalities.rs audited bounded routes.
- crates/kernel/src/real_rational_solve.rs (proposed new path)
- crates/kernel/tests/real_rational_solve_mat_sol_0301.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-010: [exact rational inequality sign charts](../../research/06_EQUATION_SOLVING.md)
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
