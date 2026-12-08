# MAT-SER-0501 — Exact recurrence nth term by companion matrix powering

v1 | specification_drafted | series | priority 77 | large | high risk | #185 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0102, MAT-LIN-0301. Reverse edges derived; owner-managed execution.

## Mathematical objective and algorithm
Constant-coefficient recurrence a_n=Σ c_j a_(n−j), initial vector reversed at index r−1. Companion matrix first row c1..cr, subdiagonal1; exponent n−r+1 by repeated square if n≥r, direct initial otherwise. Certificate binary exponent trace and exact matrix products; optionally prefix sum augment state with cumulative total (last row c1..cr,1). AP/GP existing prefix APIs reused. Order≤8,n≤1e6, exponent bit cap20, exact scalar growth may refuse; no arbitrary large Fibonacci claim under bit limit.

## Coordinator-derived public acceptance keys
Fibonacci a0=0,a1=1,a10=55; a_n=2a_(n−1),a0=3,a5=96; constant recurrence0 coefficients yields zeros after initial. Reject wrong state orientation/negative index.

## Source and exclusive proposed ownership
Check pinned source and prior audit before implementation; reuse existing Integer/Rational, DomainExpression and EvaluationContext as applicable. Proposed paths are not evidence of missing implementation.
- crates/kernel/src/recurrence_power.rs (proposed path)
- crates/kernel/tests/recurrence_power_mat_ser_0501.rs (proposed path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use checked private constructors and typed result/certificate, no production CAS/LLM or unapproved dependency. Preserve existing API, original guards, exact/approximate distinction and completeness independent of soundness. Check bit/degree/shape/depth/work/output size before allocations; shared cumulative budget including verification. Distinguish invalid, undefined, unsupported, partial, resource outcomes. Reject forged and omitted witness components.

## Acceptance and public integration
Native Rust kernel authority; route each reviewed operation through shared subsystem CLI/Python parity, no duplicate Python computation. Add unseen independently controlled fixtures, domain/degenerate/negative/boundary/budget/metamorphic and forged evidence cases. Keys above are derived, not executed tests. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and verified post-merge evidence; report unrun checks.

## Research
- ALG-020: [exact finite sequences and sums](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-063: [finite and symbolic sums, hypergeometric telescoping and recurrence verification](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
