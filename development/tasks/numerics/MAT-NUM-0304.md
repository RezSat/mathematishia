# MAT-NUM-0304 — Certified finite-difference derivative enclosure

v1 | specification_drafted | numerics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0101. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Central difference D=(f(x+h)−f(x−h))/(2h), h>0, error≤M h²/6 where M≥sup|f'''| via interval Horner for polynomial f; add outward evaluation error. Refine dyadic h until certified width or 64 attempts; no fixed epsilon, non-smooth unknown derivative unsupported. Degree≤16; verify derivative bound and arithmetic independently.

## Independently derived public keys
f=x³,x1,h1/10,D301/100,M6,error1/100 =>[3,151/50]; f=x² exact2x; h0 invalid.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/numeric_derivative.rs (proposed path)
- crates/kernel/tests/numeric_derivative_mat_num_0304.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
