# MAT-APP-0401 — Exact cash-flow present value and certified bounded IRR roots

v1 | specification_drafted | applied | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-APP-0101, MAT-SOL-0301. Reverse edges derived; owner-managed execution.

## Scope, algorithms and mathematical obligations
For integer equally spaced cash flows C_0..C_n, NPV(i)=Σ C_t/(1+i)^t with i>−1. Transform v=1/(1+i)>0, solve polynomial Σ C_t v^t=0 complete positive roots using real isolation; map i=1/v−1 exactly algebraic, all roots not arbitrary chosen. All zero flows every i>−1, nonzero constant none. Return multiple IRRs and limitations; no investment recommendation. Degree≤16, preserve timing and resource. Verify polynomial and domain bijection.

## Independently derived public keys and adversarial cases
flows −100,110 =>i1/10; −100,230,−132 gives roots i1/10,1/5; all same sign nonzero no positive v roots; all zero all rates. Reject negative v, dropped multiple IRR.

## Source and ownership
Use prior static audit and pinned live tree; check exact source and tests before implementing. Reuse exact types and checked EvaluationContext; proposed paths not verified implementations.
- crates/kernel/src/cashflow_irr.rs (proposed path)
- crates/kernel/tests/cashflow_irr_mat_app_0401.rs (proposed path)
- crates/kernel/src/lib.rs (existing path)
Private validated constructors; preserve old APIs; native Rust only; no external CAS, LLM, unapproved dependency, floating tolerance for exact equality or unchecked proof. Check intermediate size and one cumulative work budget including verification. Preserve source domain, soundness and completeness separately; return resource/partial/unsupported/undefined/invalid distinctly.

## Acceptance and interface
Bind certificate to original inputs, test forged/missing components, boundary, metamorphic, degenerate and resource cases and independently controlled unseen cases. Public keys are coordinator reasoning only, not executed tests. Rust then shared subsystem public parity and installed artifact testing; no Python solver. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence, report unavailable checks.

## Research
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
