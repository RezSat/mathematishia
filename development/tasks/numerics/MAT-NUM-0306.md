# MAT-NUM-0306 — Certified adaptive quadrature by interval subdivision

v1 | specification_drafted | numerics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0101, MAT-NUM-0105. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Continuous polynomial/rational integrand on finite interval with verified source domain; each subinterval J has range enclosure R, integral in |J|R. Sum bounds, bisect largest width contribution until tolerance or cap4096 leaves/depth32; denominator interval crossing0 subdivide, actual pole handled by improper task. Return valid enclosure with unmet target explicitly or refusal. Verify partition, each range and total width; no heuristic error as proof.

## Independently derived public keys
∫0^1 x dx one cell [0,1], two [1/4,3/4]; constant3 on[0,2] exact6; 1/x across0 invalid. Reject omitted cell.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/adaptive_quadrature.rs (proposed path)
- crates/kernel/tests/adaptive_quadrature_mat_num_0306.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
