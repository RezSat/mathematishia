# MAT-OPT-0702 — Exact transportation and assignment via min-cost flow

v1 | specification_drafted | optimization | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-DIS-0102, MAT-DIS-0101. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Finite directed network integral capacities, rational costs (possibly negative), fixed supply/demand balanced. Add super source to positive supply and sink from deficits; find feasible integral flow using max flow. If impossible, cut certifies infeasibility. For fixed-value feasible flow, residual arcs forward cap−f cost c and reverse f cost−c. Repeatedly find negative-cost residual cycle via Bellman–Ford initialized distances0 (virtual source), extract actual cycle by n predecessor steps, verify residual edges and negative total cost; augment min residual capacity integer. Cost strictly decreases; finite integral flows ensure termination (not polynomial guarantee); cap4096 augmentations. On no negative cycles, shortest-distance potentials π satisfy c(u,v)+π(u)−π(v)≥0 all residual arcs, certificate optimum: difference of feasible flows decomposes into residual cycles, each nonnegative. Transportation complete bipartite edges capacities bounded by supply; assignment unit capacities, return matching. No fractional LP or huge capacities; V≤64,E≤512, total supply≤1024, exact cost.

## Derived acceptance keys and adversarial tests
2×2 assignment costs [[1,3],[2,1]] choose diagonal cost2; offdiag cost5 residual negative cycle improves. Supply(2,1), demand(1,2), costs[[1,3],[2,1]] optimum x11=1,x12=1,x22=1 cost5. Unbalanced invalid or explicit dummy policy not automatic. Reject negative-cycle absence based on no augmenting source path, forged potentials.

## Source and ownership
Graph max-flow/min-cut existing draft; Bellman–Ford introduced specifically for residual negative costs.
- crates/kernel/src/min_cost_flow.rs (proposed path)
- crates/kernel/tests/min_cost_flow_mat_opt_0702.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-034: [discrete graph algorithms and verification](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
