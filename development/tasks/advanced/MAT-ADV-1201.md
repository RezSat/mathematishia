# MAT-ADV-1201 — Exact indexed tensor symmetries and Einstein contraction

v1 | specification_drafted | advanced | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0705, MAT-ADV-1102. Owner assigns execution. Extended scope X-117.

## Mathematical contract and implementation algorithm
Define tensor components over Q or Q-polynomial, explicit dimension, index slots upper/lower and named free/dummy indices. Validate each contracted index occurs exactly twice one upper one lower, same extent; free order explicit, reject accidental repeated free names; no implicit metric to raise/lower. Contract by finite sums, map dummy alpha-renaming canonically. Support symmetric/antisymmetric slots using verified permutations; canonicalize antisymmetric tuple with parity and duplicate index→0. For exact metric G nonsingular, raise/lower via G/G^-1, verify inverse and contraction identities. Sparse components cap4096, rank≤4, dimension≤4, index budget. No symbolic dimension or full abstract tensor canonicalization.

## Derived acceptance keys and adversarial cases
δ^i_j v^j=v^i; antisymmetric A_ii=0, A_12=−A_21; metric diag(2,3), lower vector(1,1)->(2,3). Reject repeated index three times or wrong variance.

## Public operation
tensor.indexed_contract (Q): tensors:[IndexedTensor],free_indices:[S],metric:Mat optional -> tensor,contraction_and_symmetry_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/indexed_tensor.rs (proposed)
- crates/kernel/tests/indexed_tensor_adv_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
