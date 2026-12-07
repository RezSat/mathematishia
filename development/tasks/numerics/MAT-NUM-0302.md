# MAT-NUM-0302 — Directed dyadic rounding and precision representation

v1 | specification_drafted | numerics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0201, MAT-NUM-0101, MAT-NUM-0001. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Finite dyadic m·2^e normalized odd m except zero; to round p/q on grid2^e scale rational exactly and Euclidean divrem, lower floor, upper floor+1 iff remainder nonzero. Verify containment and width≤2^e, exact endpoints and negatives. Apply outward rounding to exact interval arithmetic reference results, no efficient floating backend claim. |e|≤4096 and mantissa≤4096 bits; preflight shifts, precision request separate from accuracy.

## Independently derived public keys
1/3 grid1/8 ->[1/4,3/8]; −1/3 ->[−3/8,−1/4]; 1/2 exact; reject inward rounding, huge exponent.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/dyadic_interval.rs (proposed path)
- crates/kernel/tests/dyadic_interval_mat_num_0302.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
