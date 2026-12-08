# MAT-DIS-1301 — Exact shortest Hamiltonian cycle and traveling-salesman bounds

v1 | specification_drafted | discrete | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-DIS-0301, MAT-OPT-1101. Owner assigns execution. Extended scope X-152.

## Mathematical contract and implementation algorithm
For complete or sparse directed graph rational edge weights (negative allowed, finite cycle), fixed start s, Held–Karp DP D[S,j]=min cost path from s visiting exactly subset S containing s and ending j. Base D[{s},s]=0, others ∞; recurrence over predecessor i∈S\{j}, missing edge excluded. Final min_j D[V,j]+w(j,s), recover path, verify every state minimum by recomputation and path visits each vertex once. If all ∞ prove no Hamiltonian cycle; cap n≤16 and states≤2^16*16 preflight budget, resource no optimal claim. n1 cycle convention explicit zero tour vs self-loop required; n2 directed back edge. No approximate heuristic as exact. For larger graph future branch bound with admissible lower, not this task.

## Derived acceptance keys and adversarial cases
triangle weights all1 optimum3; directed graph no return edge no tour; four-city square unit edges diagonals2 optimum4. Reject repeated vertex or omitted DP predecessor.

## Public operation
graph.tsp_exact (Q): graph:WeightedGraph,start:N -> tour,cost_or_no_tour,dp_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/held_karp_tsp.rs (proposed)
- crates/kernel/tests/held_karp_tsp_dis_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-034: [discrete graph algorithms and verification](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
