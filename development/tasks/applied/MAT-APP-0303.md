# MAT-APP-0303 — Unit-aware Newtonian force, work and energy

v1 | specification_drafted | applied | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-APP-0102, MAT-APP-0103. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Typed SI dimensions M,L,T, mass>0 and rational vectors≤3; F=ma,p=mv,K=m||v||²/2, work F·d constant force, mgh with declared reference/g≥0. Verify dimensional equality before arithmetic; ΔK=Wnet only for stated net force and kinematic consistency. No inferred omitted force or engineering safety recommendation. Exact scalar budgets.

## Independently derived public keys
m2,a3 ->6N; v4 ->16J; F(3,4),d(2,0) work6J; meters+seconds invalid. Reject magnitude product replacing dot.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/mechanics.rs (proposed path)
- crates/kernel/tests/mechanics_mat_app_0303.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-035: [units, financial mathematics and cash-flow verification](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-076: [applied mathematics — units, finance and mechanics](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
