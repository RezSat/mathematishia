# MAT-NUM-0301 — Certified exp and log range reduction

v1 | specification_drafted | numerics | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0101, MAT-NUM-0103, MAT-NUM-0202. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
For rational x choose k≥0 such |x|/2^k≤1, enclose exp(x/2^k), square interval k times. For x>0 log choose integer k with y=x/2^k∈[1,2), enclose log y+k log2 by sign-aware interval arithmetic. e=exp1. Choose k by exact comparisons, refine precision until final width target or cap. Verify each interval operation and target; |k|≤256, max16 attempts, bit/work caps, no guarantee for huge x. Exact rational input singleton, approximate input declared enclosure.

## Independently derived public keys
exp0=1, log1=0; exp2 contains exp1²; log(1/8)=−3ln2; log0 undefined; reject negative-k endpoint swap or width falsely achieved.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/elementary_enclosures.rs (proposed path)
- crates/kernel/tests/elementary_enclosures_mat_num_0301.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
