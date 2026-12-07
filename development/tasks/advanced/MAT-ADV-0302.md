# MAT-ADV-0302 — Finite ring and field table validation

v1 | specification_drafted | advanced | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-DIS-0103. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Validate n×n tables, labels in range; additive abelian group, associative multiplication, both distributive laws, unit distinct from0 for field, nonzero multiplicative abelian group. Return failed axiom witness indices or exhaustive certificate. Finite commutative ring field iff every nonzero unit; no primality inferred from cardinality. n≤32, O(n³), validate shape before allocation; prime residue field reuse existing.

## Independently derived public keys
Z/4 ring yes field no 2·2=0; Z/5 field; singleton zero ring not field; reject missing distributivity.

## Source and proposed ownership
finite_field.rs and MAT-DIS-0103.
- crates/kernel/src/finite_ring.rs (proposed path)
- crates/kernel/tests/finite_ring_mat_adv_0302.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-051: [finite-field factorization beyond divisor enumeration](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
