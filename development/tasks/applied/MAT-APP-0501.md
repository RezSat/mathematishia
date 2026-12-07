# MAT-APP-0501 — Discrete actuarial premium equivalence and prospective reserves

v1 | specification_drafted | applied | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-APP-0302. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Finite term model end-year death benefit B and annuity-due premium at survival ages, interest i>−1, no expenses or profit. Net premium P=B A_x:n / ä_x:n, denominator>0. Prospective reserve at integer duration t just before premium, conditional survival at x+t: V_t=B A_(x+t):(n−t)−P ä_(x+t):(n−t); after premium add P, explicitly timing. Verify initial V0=0 net equivalence, V_n=0, recursion (V_t+P)(1+i)=q_(x+t) B+p_(x+t)V_(t+1) (if premium due and benefit at next year). l_age>0 or undefined conditioning, horizon≤120. No regulation/pricing recommendation.

## Coordinator-derived public acceptance keys
l=(100,80,60),i0,B100,n2: A=.4,annuity1.8,P=200/9; V1=25−200/9=25/9; recursion P=20+.8*25/9=200/9. Reject mixing after-premium reserve.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/actuarial_reserve.rs (proposed path)
- crates/kernel/tests/actuarial_reserve_mat_app_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
