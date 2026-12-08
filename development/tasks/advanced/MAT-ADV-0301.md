# MAT-ADV-0301 — Exact Gaussian rational complex arithmetic

v1 | specification_drafted | advanced | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Represent a+bi as canonical rational pair; add, multiply (ac−bd,ad+bc), conjugate, norm², inverse conjugate/norm² iff nonzero. Horner Q(i)[z] and signed integer powers via repeated squaring. No complex ordering, branch log/sqrt excluded; abs exact nonnegative radical. Verify multiplication/inverse, degree≤32, exponent bits≤256, context cap; reuse quadratic field if compatible.

## Independently derived public keys
(1+i)(1−i)=2; inverse(1+i)=(1−i)/2; i²=−1; z²+1 at i zero; norm²(3+4i)=25; zero inverse undefined.

## Source and proposed ownership
quadratic_field.rs existing selected quadratic arithmetic; reconcile duplication.
- crates/kernel/src/complex_rational.rs (proposed path)
- crates/kernel/tests/complex_rational_mat_adv_0301.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-001: [normalized exact rationals](../../research/04_MATHEMATICAL_FOUNDATIONS.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
