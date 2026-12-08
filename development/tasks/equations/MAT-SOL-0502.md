# MAT-SOL-0502 — Exact univariate rational powers with real principal-domain rules

v1 | specification_drafted | equations | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SOL-0302, MAT-ARI-0301, MAT-SOL-0201. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Admit P(x)^(m/n)=Q(x), coprime m,n positive integers≤8, real nth-root interpretation: n even P≥0 and Q≥0; n odd root signed, Q≥0 iff m even. Equivalent P^m=Q^n plus branch guards: n odd,m odd no sign restriction; n odd,m even Q≥0; n even Q≥0,P≥0. For negative exponent use reciprocal Q≠0 and P≠0, explicit transformed equation; original guards preserved. Exact polynomial root/sign solver, degree growth≤16. Verify theorem via unique real odd root or nonnegative even root; no principal complex power or nested powers.

## Coordinator-derived public acceptance keys
x^(2/3)=4 ->x=±8; x^(1/2)=−2 empty; x^(1/3)=−2 ->−8; x^(−1/2)=1/2 ->4; reject zero for negative exponent and extraneous signs.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/rational_power_solve.rs (proposed path)
- crates/kernel/tests/rational_power_solve_mat_sol_0502.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-003: [exact principal square roots and radicals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-009: [solution-set semantics and reversible algebra](../../research/06_EQUATION_SOLVING.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-053: [semialgebraic equations, inequalities and cylindrical algebraic decomposition](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
