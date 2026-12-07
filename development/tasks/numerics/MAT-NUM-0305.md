# MAT-NUM-0305 — Interval Newton refinement with existence separation

v1 | specification_drafted | numerics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0101, MAT-NUM-0104. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Polynomial f, I, midpoint m, derivative enclosure D excludes0; N=m−f(m)/D. Mean value implies roots in I lie N; intersect, empty excludes roots. Existing sign change/exact root cert preserves existence, D excludes0 uniqueness; contraction alone not claimed existence. If D contains0 use certified bisection/unknown. Width goal or128 iterations, verify all arithmetic, no all-roots claim without Sturm.

## Independently derived public keys
x²−2,I[1,2],m3/2,D[2,4],N[11/8,23/16]; derivative crossing0 refuses; reject narrow interval without existence proof.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/interval_newton.rs (proposed path)
- crates/kernel/tests/interval_newton_mat_num_0305.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-038: [root finding and certified uniqueness](../../research/17_NUMERICAL_METHODS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-061: [numerical root-finding with existence, uniqueness and completeness](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
