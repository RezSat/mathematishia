# MAT-ALG-0001 — Review ring/field representations and exact conversion boundaries

**Review-gated architecture task; not worker-ready.** Baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50; priority 95, complexity expert, high risk, issue #185. Capabilities: coordinator, github-read. Prerequisites MAT-SEM-0001. Ownership development/contracts/representations.md. Research: A-001, A-003. No edits outside declared paths; coordinator policy work only through reviewed PR.

## Objective and boundaries
Review existing Integer/Rational, polynomial coefficient domain, normalized representation, algebraic field identity/selected embedding and explicit conversions. Read `crates/kernel/src/polynomial.rs`, `finite_field.rs`, `finite_field_factorization.rs`, `exact_matrix.rs`, `crates/mathema/src/lib.rs` (all paths relative to root; kernel module paths under crates/kernel/src).

## Acceptance and failure cases
Use contract representations.md; check 1/2 canonical equivalence to 2/4, zero denominator rejection, F5 inverse of 2 is 3, F5 vs F7 operands rejected, distinct real roots with equal defining polynomial but distinct isolating intervals. Verify no implicit conversion across incompatible embeddings. Review theorem and resource limits, exact API reuse and license.

## Completion
Record exact source symbols, reviewed contracts, independent expected values and actual test outcomes, prerequisite proof, proposed ownership changes and unsupported domains. For implementation candidates require four local Rust checks as relevant, seven existing exact-head CI jobs, distinct independent review, focused PR and post-merge evidence. Inapplicable or unavailable checks explicitly recorded; missing critical evidence keeps task gated. No autonomous writes to main. Preserve research IDs and update checkpoint and registry in reviewed integration; do not mark complete from a file or self-report.
