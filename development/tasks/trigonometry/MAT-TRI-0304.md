# MAT-TRI-0304 — Tangent-half-angle rational trig equation families

v1 | specification_drafted | trigonometry | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-TRI-0301, MAT-TRI-0101, MAT-SOL-0301. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Single affine u=ax+b, a≠0; rational sin/cos/tan substitute t=tan(u/2), solve guarded numerator real roots; each t ->2atan(t)+2πk, principal atan range, inverse affine. Check omitted oddπ angles separately, identity zero returns all defined angles with exclusions. a=0 constant/undefined; finite interval only certified ordering. Degree≤8,32 families.

## Independently derived public keys
sin u=0 t0 plus oddπ gives kπ; cos u=−1 oddπ only; sin²u=1 π/2+kπ; reject lost oddπ and pole.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/trig_equations.rs (proposed path)
- crates/kernel/tests/trig_equations_mat_tri_0304.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-011: [complete affine periodic solving over R](../../research/07_TRIGONOMETRY.md)
- ALG-012: [trigonometric identity verification](../../research/07_TRIGONOMETRY.md)
- ALG-072: [inverse trigonometric and parametric equation sets](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
