# MAT-OPT-1101 — Certified mixed-integer linear branch and bound

v1 | specification_drafted | optimization | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-OPT-0701, MAT-OPT-0501. Owner assigns execution. Extended scope X-090.

## Mathematical contract and implementation algorithm
Input rational linear inequalities with explicit finite rational box for all integer variables; continuous variables bounded in initial slice, objective maximize. Each node adds integer bounds, solves LP with exact primal/dual/Farkas certificate. If infeasible prune; if LP optimal bound≤incumbent prune; if LP optimizer integer on designated coordinates update incumbent and prune; else pick first fractional integer x_i=v, branch x_i≤floor v and x_i≥ceil v. Covers all integer feasible points disjoint, finite integer box ensures termination under unlimited nodes. Maintain queue bounds; global upper=max(incumbent, certified bound of every unresolved node), if node LP unresolved inherit parent bound, root bound maybe unknown. Return exact optimum only all nodes pruned, infeasible only exhaustive with certificates, partial gap otherwise. No LP approximate bounds accepted. Cap nodes4096,n≤8,m≤32 subject simplex caps, integer span≤1024.

## Derived acceptance keys and adversarial cases
max x+y s.t.2x+2y≤5,0≤x,y≤3 integers optimum2, LP bound2.5; mixed x integer,y continuous max x+y s.t.x≤1.5,y≤.5 ->1.5. Reject pruning by rounded objective or branch omission.

## Public operation
optimization.mixed_integer_linear (Q): constraints:[AffineRelation],objective:Vec,box:Box,integer_indices:[N] -> incumbent,global_bound,branch_certificates,status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/milp_branch_bound.rs (proposed)
- crates/kernel/tests/milp_branch_bound_opt_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-036: [linear programming contract](../../research/16_APPLIED_MATHEMATICS.md)
- ALG-071: [exact linear programming and convex optimization certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
