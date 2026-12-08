# MAT-DIS-0902 — Strongly connected components and certified bipartite matching

v1 | specification_drafted | discrete | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-DIS-0301, MAT-DIS-0102. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-036.

## Mathematical contract and implementation algorithm
SCC by Kosaraju: DFS finish order original, traverse transpose descending finish, components. Verify partition, within each strongly connected via forward/reverse spanning reachability from representative, condensation DAG topological order (acyclic implies maximal SCC). Bipartite matching with declared disjoint left/right labels, unit capacity source→L→R→sink, exact maxflow; matched edges flow1. Verify no shared endpoint; from residual reachability Z after max flow, vertex cover (L\Z)∪(R∩Z), verify covers every edge and cardinality=matching size, proves maximum by weak duality. No general nonbipartite blossom. V≤256,E≤4096, work bounded.

## Derived acceptance keys and adversarial tests
directed a↔b,b→c SCC {a,b},{c}; isolated vertex own. Bipartite L={a,b},R={1,2},edges a1,a2,b1 max matching a2,b1 size2. Empty edges matching0 cover0. Reject missing condensation cycle or cover smaller than matching.

## Source and proposed exclusive ownership
Graph flow and topological tasks.
- crates/kernel/src/graph_components_matching.rs (proposed path)
- crates/kernel/tests/graph_components_matching_mat_dis_0902.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-034: [discrete graph algorithms and verification](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
