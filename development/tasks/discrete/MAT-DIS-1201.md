# MAT-DIS-1201 — Exact graph spanning-tree counts and Laplacian certificates

v1 | specification_drafted | discrete | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-DIS-0301, MAT-LIN-0301. Owner assigns execution. Extended scope X-118.

## Mathematical contract and implementation algorithm
For finite undirected loopless multigraph with nonnegative integer multiplicities, Laplacian L diag degree, offdiag −edge count. Delete any one row/col, determinant exact gives number of spanning trees by Kirchhoff theorem independently reviewed (proof Cauchy–Binet of oriented incidence matrix, each n−1 edge subset determinant ±1 iff tree else0). For rational nonnegative edge weights determinant weighted sum products, not integer count. Disconnected graph count0 with reachability proof; n1 count1 empty tree; n0 policy explicit undefined/count0 not confused. n≤16 existing exact matrix cap, edge≤512; verify Laplacian, minor and determinant. Optional enumerate tiny n≤5 as independent oracle.

## Derived acceptance keys and adversarial cases
K3 count3; path4 count1; K4 count16; disconnected0. Two vertices with3 parallel edges count3. Reject loop counted degree/tree or weighted result called count.

## Public operation
graph.spanning_tree_count (Z|Q): vertex_count:N,edges:[{from:N,to:N,weight:Q}] -> count_or_weighted_sum,laplacian_determinant_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/matrix_tree.rs (proposed)
- crates/kernel/tests/matrix_tree_dis_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-026: [exact linear systems, determinant, rank](../../research/12_LINEAR_ALGEBRA.md)
- ALG-034: [discrete graph algorithms and verification](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
