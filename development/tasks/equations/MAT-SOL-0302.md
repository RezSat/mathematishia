# MAT-SOL-0302 — Principal square-root equation with polynomial right hand side

v1 | specification_drafted | equations | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0201, MAT-ALG-0203. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Admit sqrt(P(x))=Q(x) with rational polynomials degree<=4, real principal root, explicit original guards. Equivalence to P−Q²=0 AND Q>=0 AND P>=0 on defined domain, not just squaring. Use Boolean univariate solver; if polynomial identity zero, still solve sign/domain constraints. Certificate exact polynomial expansion and all cells, verify inverse implication from nonnegative unique root. No nested radicals or complex roots.

## Independently derived public acceptance keys
sqrt(x+2)=x -> x=2 (−1 rejected); sqrt(x²)=x -> [0,∞); sqrt(x)=−1 empty; sqrt(−1)=0 undefined everywhere. Reject squared-only answer, wrong root sign, omitted interval, huge degree.

## Source and ownership
analytic_semantics.rs bounded radicals; source equation dispatch inspected previously.
- crates/kernel/src/radical_equations.rs (proposed new path)
- crates/kernel/tests/radical_equations_mat_sol_0302.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-003: [exact principal square roots and radicals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
