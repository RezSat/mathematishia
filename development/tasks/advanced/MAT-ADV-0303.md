# MAT-ADV-0303 — Finite group subgroups, cosets and homomorphisms

v1 | specification_drafted | advanced | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-DIS-0103. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Given verified table, nonempty H subgroup iff ab^-1∈H for all a,b. Enumerate left cosets gH, verify partition/equal size; normal iff left/right cosets agree all g; quotient table only normal, representative independence checked. Homomorphism map verifies f(ab)=f(a)f(b), kernel/image. n≤32, O(n³), no abstract presentation solving.

## Independently derived public keys
Z/6 H={0,3}, quotient Z/3, map mod3 kernel H; {0,2} not subgroup. Reject invalid normality or forged coset.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/group_operations.rs (proposed path)
- crates/kernel/tests/group_operations_mat_adv_0303.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-034: [discrete graph algorithms and verification](../../research/15_ADVANCED_MATHEMATICS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
