# MAT-VIS-1201 — Certified parametric curve topology for rational polynomial segments

v1 | specification_drafted | visualization | #185 | high risk | priority 76 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-VIS-0301, MAT-NUM-0702, MAT-GEO-0103. Owner assigns execution. Extended scope X-125.

## Mathematical contract and implementation algorithm
Admit polynomial parametric γ(t)=(P(t),Q(t)), t∈[a,b] rational. Partition by complete roots P',Q' and common zeros; on open interval if either coordinate strictly monotone (sign proof), arc injective; stationary singleton explicit. Enclose each arc by Bernstein coordinate ranges, subdivide for chord approximation with certified deviation bound sup||γ''|| (h²/8 per component linear interpolation error). For distinct parameter cells whose coordinate boxes disjoint, prove no intersection; overlapping boxes unresolved unless solve P(s)=P(t),Q(s)=Q(t), s≠t via RUR/CAD with guards. No claim global simple curve merely each segment injective. Output parameter intervals, points/boxes, topology evidence, uncertainty. Cap degree≤8,cells4096, exact algebraic endpoints, rational subdivision.

## Derived acceptance keys and adversarial cases
γ(t)=(t²,t³),[-1,1], stationary0 cusp, injective each side, y strictly increasing except0. γ(t)=(t²,0) retraces, overlapping cells cannot claim simple. Reject chord error from sample only.

## Public operation
visualization.parametric_certified (R): coordinates:[Poly,Poly],interval:Interval,tolerance:Q -> segments,deviation_bounds,intersection_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/parametric_curve_cells.rs (proposed)
- crates/kernel/tests/parametric_curve_cells_vis_1201.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-042: [discontinuity-aware explicit function plots](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-070: [exact Euclidean/coordinate geometry and robust predicates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
