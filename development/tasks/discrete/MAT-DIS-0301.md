# MAT-DIS-0301 — Graph connectivity, topological order and minimum spanning trees

v1 | specification_drafted | discrete | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-DIS-0101. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Undirected BFS components certify paths to root and no cross-edge. Directed Kahn topological order; residual DFS extracts actual directed cycle with verified edges. Kruskal for rational weights (negative allowed), deterministic edge IDs, DSU; verify connected acyclic tree and every non-tree edge weight≥max on tree path (exchange criterion); disconnected forest per component. V≤256,E≤4096, no directed MST claim.

## Independently derived public keys
Triangle weights1,2,3 MST3; isolated vertex component; a→b→a cycle; a→b→c order; reject heavier tree and forged path.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- crates/kernel/src/graph_structure.rs (proposed path)
- crates/kernel/tests/graph_structure_mat_dis_0301.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)
Use private checked result/certificate constructors; preserve legacy contracts and explicit domain, invalid, undefined, partial, unsupported and resource outcomes. Native Rust, no external CAS/LLM or unapproved dependencies. Charge cumulative work across child operations and verifier, check bits, degree, shapes, allocation, expression depth, output and certificate limits before work. Reject forged witnesses and missing cases; exact equality never numerical tolerance.

## Public integration and acceptance
Rust kernel first unless explicit adapter task; route reviewed operations through corresponding shared CLI/Python parity specification, no duplicated Python math. Verify source/guards, soundness and completeness separately; public keys are coordinator-derived, not executed tests. Add independent unseen keys, negative/domain/degenerate/budget/metamorphic and mutated-certificate fixtures. Actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent review and post-merge evidence; report unavailable checks.

## Research
- ALG-034: [discrete graph algorithms and verification](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
