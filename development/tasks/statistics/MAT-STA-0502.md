# MAT-STA-0502 — Exact geometric and negative-binomial distribution family

v1 | specification_drafted | statistics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0101, MAT-SER-0103. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Parameter p∈(0,1], integer r≥1; count failures K before rth success, PMF C(k+r−1,k)p^r(1−p)^k for k≥0; r=1 geometric, p=1 deterministic0. Exact rational recurrence p_(k+1)/p_k=(k+r)/(k+1)(1−p). CDF finite sum; mean r(1−p)/p,var r(1−p)/p² via PGF [p/(1−(1−p)z)]^r, normalization at1. Quantile min k CDF≥q, q∈(0,1); q=1∞ except p1. k≤4096,r≤64, exact work; no alternate count trials without explicit shift.

## Coordinator-derived public acceptance keys
p1/2,r1 P0=1/2,P1=1/4,mean1,var2; r2 P0=1/4,P1=1/4,mean2,var4; p1 deterministic. Reject p0 and wrong trials/failures indexing.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/negative_binomial.rs (proposed path)
- crates/kernel/tests/negative_binomial_mat_sta_0502.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
