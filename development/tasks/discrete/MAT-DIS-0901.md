# MAT-DIS-0901 — Certified directed shortest paths with negative edges and cycle witnesses

v1 | specification_drafted | discrete | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-DIS-0101. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-036.

## Mathematical contract and implementation algorithm
Graph directed, Q weights, V≤128,E≤2048. Bellman–Ford distances initialized source0, others unreachable; iterate up to |V|−1 full relaxations in stable edge order, predecessor witness. If further reachable relaxation possible, extract reachable negative cycle by predecessor chain n steps; verify cycle edges, total weight<0 and source reachability, then mark vertices reachable from certified negative cycles as −∞ only when proof path from cycle to vertex. For complete classification of all affected vertices, collect all vertices relaxable on nth pass then BFS forward; prove every affected reachable negative-cycle descendant included and each marked has witness (review theorem, or only certified subset with unresolved rest). Unaffected finite distances verify all edges among finite reachable nodes satisfy d(v)≤d(u)+w, path attaining each d; unreachable proof graph reachability. No negative cycle reachable -> complete finite/unreachable. For target-specific return −∞ only if source→cycle→target. Work O(VE), cap, exact bits.

## Derived acceptance keys and adversarial tests
s→a weight1,a→b−2,s→b3 =>d(b)=−1. reachable a→a−1, b reachable from a =>−∞; separate disconnected negative cycle does not affect s. Reject using Dijkstra with negative weights, cycle not reachable, finite path cost not optimum.

## Source and proposed exclusive ownership
MAT-DIS-0101 nonnegative shortest paths; min-cost flow can reuse cycle detection.
- crates/kernel/src/bellman_ford.rs (proposed path)
- crates/kernel/tests/bellman_ford_mat_dis_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-034: [discrete graph algorithms and verification](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
