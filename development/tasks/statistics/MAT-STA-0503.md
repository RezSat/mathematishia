# MAT-STA-0503 — Contingency tables and exact Fisher test

v1 | specification_drafted | statistics | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-STA-0302. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Nonnegative integer 2×2 table, margins fixed for Fisher null; X top-left hypergeometric with N total,K first-column total,n first-row total. Two-sided probability ordering sum of supported tables with PMF≤observed (ties inclusive), one-sided tails explicit. Pearson χ² for general r×c with positive expected counts E=row*col/N, sum(O−E)²/E and df=(r−1)(c−1); p-value only after reviewed distribution, warn asymptotic assumptions not guaranteed. Empty margins invalid or explicitly removed with report, no silent removal. N≤512 Fisher, r,c≤16 Pearson.

## Coordinator-derived public acceptance keys
[[1,1],[1,1]] Fisher two-sided1, χ²0; [[2,0],[0,2]] N4,K2,n2 observed k2 p1/6, two-sided1/3; reject expected0 and noninteger counts.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/contingency.rs (proposed path)
- crates/kernel/tests/contingency_mat_sta_0503.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-074: [distributions, tails and exact probability](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-075: [statistical inference, regression and estimation](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
