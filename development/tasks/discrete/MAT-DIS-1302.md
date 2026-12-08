# MAT-DIS-1302 — Exact bounded knapsack and subset-sum dynamic programming

v1 | specification_drafted | discrete | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-OPT-0501, MAT-DIS-0301. Owner assigns execution. Extended scope X-153.

## Mathematical contract and implementation algorithm
0/1 knapsack integer nonnegative weights, rational values (negative allowed), capacity W integer≥0. DP over items i and capacity c: D_i(c)=max(D_(i−1)(c),v_i+D_(i−1)(c−w_i) if w_i≤c), base0; zero-weight item once due prior row, ties deterministic exclude. Verify all recurrence values or compressed row trace, recover subset and exact weight/value; no reuse of same item. Subset sum exact target with boolean reachable DP, witness subset or exhaustive none. Cap n≤256,W≤10000,total cells≤1e6, bit/work. For huge W resource or meet-in-middle separate, no pseudo-polynomial scalability claim.

## Derived acceptance keys and adversarial cases
weights(2,3,4),values(3,4,5),W5 optimum7 items1,2; zero weight positive included once; subset sum target1 for weights2,3 none. Reject descending/ascending in-place update reuse or fractional knapsack mistaken.

## Public operation
optimization.knapsack_exact (Q): weights:[N],values:Vec,capacity:N,query:knapsack|subset_sum -> subset,optimal_value_or_existence,dp_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/knapsack_dp.rs (proposed)
- crates/kernel/tests/knapsack_dp_dis_1302.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-031: [discrete distributions and combinatorics](../../research/14_PROBABILITY_STATISTICS.md)
- ALG-034: [discrete graph algorithms and verification](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
