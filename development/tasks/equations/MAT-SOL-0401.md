# MAT-SOL-0401 — General bounded real absolute-value equations and piecewise sign cells

v1 | specification_drafted | equations | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0201, MAT-ALG-0203. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
Admit sum of ≤8 terms c_i|p_i(x)| plus polynomial p0, p_i Q degree≤4, relation =,≤,≥,<,>. Partition R by all roots of p_i plus source guard roots; on open cells replace |p_i| by sign*p_i, solve polynomial relation restricted to cell using Boolean solver, at singleton evaluate exact sign and value. Zero polynomials no roots/cell splits. Certificate root coverage and each sign rewrite, restricted solution cell union; no expansion of all 2^n signs. Total degree≤32 and cells≤65, shared budget. Preserve existing affine abs solver and only expand beyond it.

## Independently derived public keys and adversarial cases
|x²−1|=1 =>x=0,±sqrt2; |x|+|x−1|=1 =>[0,1]; |x²|<0 empty; guard x≠0 removes0. Reject lost endpoints or incorrect sign at negative branch.

## Source and ownership
absolute_equations.rs existing affine/piecewise; inspect supported routes.
- crates/kernel/src/absolute_polynomial.rs (proposed path)
- crates/kernel/tests/absolute_polynomial_mat_sol_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-010: [exact rational inequality sign charts](../../research/06_EQUATION_SOLVING.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
