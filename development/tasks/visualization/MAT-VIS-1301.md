# MAT-VIS-1301 — Certified adaptive contour and vector-field level-set data in 2D

v1 | specification_drafted | visualization | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-VIS-0701, MAT-VIS-1201, MAT-NUM-0702. Owner assigns execution. Extended scope X-155.

## Mathematical contract and implementation algorithm
Given polynomial f(x,y), viewport rational and levels ℓ_i rational distinct sorted, process each F_i=f−ℓ_i with certified empty/regular graph cell tests from MAT-VIS-0701. Share derivative range cache keyed by exact source/box (not level only for F sign), output level IDs and arc witnesses; adjacent level curves cannot intersect since distinct exact values, but visual polyline approximations may cross if uncertainty overlaps, label uncertainty not topology. For field grad f attach oriented gradient box and zero-gradient singular flags, no normalized direction if norm lower0. Adaptive partition budget global across levels, unresolved cell retained; no inferred topology by marching squares corners. Cap levels32,cells8192,degree6.

## Derived acceptance keys and adversarial cases
f=x²+y² levels1,4 disjoint circles, singular level0 origin unresolved/point via exact proof. f=x levels0,1 vertical lines. Reject merging distinct levels or normalizing zero gradient.

## Public operation
visualization.contour_certified (R): polynomial:MVPoly,levels:Vec,viewport:Box,tolerance:Q -> level_arcs,empty_unknown_cells,gradient_data,certificates. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/contour_data.rs (proposed)
- crates/kernel/tests/contour_data_vis_1301.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-042: [discontinuity-aware explicit function plots](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-043: [implicit curves and inequality regions](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
