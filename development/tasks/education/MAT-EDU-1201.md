# MAT-EDU-1201 — Checked row-operation teaching traces for linear systems and determinants

v1 | specification_drafted | education | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-EDU-0301. Owner assigns execution. Extended scope X-128.

## Mathematical contract and implementation algorithm
For exact elimination, typed step {before augmented matrix, elementary row op, after, pivot metadata}. Swap rows, scale by nonzero rational, add multiple other row; verify every entry, equivalence of solution set via invertibility. Determinant tracking factor −1 swap, c scale, unchanged row-add; rectangular determinant unsupported. Teach RREF pivot/free variables and inconsistent row [0..0|nonzero], derive affine basis with checked original solve certificate. Student proposed row operation validation exact, identify first mismatching entry; no inferred arbitrary row equivalence from visual. Cap matrix≤8,steps≤128, trace cap partial separate result.

## Derived acceptance keys and adversarial cases
[[1,2|3],[2,4|6]] R2−2R1 ->zero row, affine x=3−2t,y=t. Swapping two rows flips det. Scale by0 invalid. Reject row ops on coefficient part only without rhs.

## Public operation
education.matrix_steps (Q): matrix:Mat,rhs:Vec optional,method:rref|determinant,proposed_step optional -> checked_steps,solution_or_det,trace_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/matrix_teaching.rs (proposed)
- crates/kernel/tests/matrix_teaching_edu_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
