# MAT-SOL-0501 — Parametric linear systems by exact univariate minor strata

v1 | specification_drafted | equations | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0303, MAT-LIN-0301, MAT-ALG-0201. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
For A(t)x=b(t), entries Q[t], size≤3, degree≤2, enumerate all minors of A and augmented matrix (including 1×1), isolate all nonzero minor polynomial roots; on open cells rank constant by nonvanishing sign, at algebraic endpoints evaluate exact minors. Classify inconsistent rankAug>rankA, unique rankA=n, affine otherwise. On each cell choose deterministic nonzero pivot minor, express free variables and particular solution by Cramer's rule over Q(t) with pivot nonzero guard. At singleton solve using selected algebraic arithmetic or return classified rank and unresolved representation. Verify each minor/root cell coverage, rank and symbolic solution. Cap total minors≤64 and roots≤128; no multivariate parameter CAD.

## Coordinator-derived public acceptance keys
t x=1 -> t0 inconsistent, other x=1/t; t x=t ->t0 all, other1; [[t,0],[0,1]] rank changes0. Reject dividing by pivot at zero or dropping singular stratum.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/parameter_linear_system.rs (proposed path)
- crates/kernel/tests/parameter_linear_system_mat_sol_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
