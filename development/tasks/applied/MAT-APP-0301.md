# MAT-APP-0301 — Exact loan amortization schedules

v1 | specification_drafted | applied | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-APP-0101. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Principal P≥0, rate i>−1 per period, n=1..360 end payments. A=P i/[1−(1+i)^−n] if i≠0 else P/n; B_k=(1+i)B_(k−1)−A; interest iBprev, principal A−interest. Verify B0=P,Bn=0,sum principal=P, discounted cash flows. Exact rational, no currency rounding or irregular timing without separate policy.

## Independently derived public keys
P100,i0,n4 A25; i1/10,n1 A110; n2 A1210/21; reject n0,i≤−1 and rounding falsely exact.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/loan_schedule.rs (proposed path)
- crates/kernel/tests/loan_schedule_mat_app_0301.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
