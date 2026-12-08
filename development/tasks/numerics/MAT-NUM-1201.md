# MAT-NUM-1201 — Certified interval linear-system enclosure by contraction

v1 | specification_drafted | numerics | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0802, MAT-LIN-0301, MAT-NUM-1101. Owner assigns execution. Extended scope X-105.

## Mathematical contract and implementation algorithm
For rational interval matrix A and interval rhs b, seek enclosure of every solution for each A∈box,b∈box and nonsingularity. Choose center A0,b0, rational inverse candidate R nonsingular, x0=R b0. E=I−R A interval matrix, q=||E||∞ upper. If q<1, each A invertible by Neumann theorem (R invertible); residual enclosure d=R(b−A x0), ||x−x0||∞≤||d||∞/(1−q). Initial box X=x0±bound; refine X←X∩(x0+d+E(X−x0)), preserve all solutions. Return universal enclosure, not exact range; q≥1 unknown not singular. Verify bound and norm, independent interval inputs no correlation assumed; optional tighter structured correlation later. n≤8, refinements≤32, actual achieved width may not beat input uncertainty.

## Derived acceptance keys and adversarial cases
A=[2,3],b=[4,4], R=2/5, x0=8/5, q1/5, solution set [4/3,2] contained. Exact A=2,b4 gives singleton2. A interval contains0 fails uniqueness. Reject using center determinant only.

## Public operation
numeric.interval_linear_solve (R): matrix:[[Interval]],rhs:Box,inverse_candidate:Mat optional -> solution_box,nonsingularity_certificate_or_unknown. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/interval_linear_system.rs (proposed)
- crates/kernel/tests/interval_linear_system_num_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-061: [numerical root-finding with existence, uniqueness and completeness](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
