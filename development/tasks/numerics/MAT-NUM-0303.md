# MAT-NUM-0303 — Certified sine and cosine evaluation

v1 | specification_drafted | numerics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0201, MAT-NUM-0101. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
For rational |x|≤1 use alternating Taylor series and next-term bounds. For larger |x| halve until small, use repeated interval double-angle sin2u=2sc,cos2u=c²−s² and clamp to known [−1,1]. Refine input series precision to attain output width; 16 halvings,128 terms,16 attempts. Verify term recurrence, decreasing magnitudes, tail and all interval ops. No inverse evaluation claim; monotone inverse bisection future.

## Independently derived public keys
sin0=0 cos0=1; sin1∈[5/6,101/120], cos1∈[1/2,13/24]; sin odd. Reject forged tail or unmet precision.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/trig_enclosures.rs (proposed path)
- crates/kernel/tests/trig_enclosures_mat_num_0303.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-012: [trigonometric identity verification](../../research/07_TRIGONOMETRY.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
