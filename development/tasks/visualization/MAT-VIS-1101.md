# MAT-VIS-1101 — Certified interval implicit surface exclusion and regular graph patches

v1 | specification_drafted | visualization | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-VIS-0701, MAT-NUM-0702. Owner assigns execution. Extended scope X-094.

## Mathematical contract and implementation algorithm
For polynomial F(x,y,z), box rational. If interval F excludes0 mark empty; otherwise if derivative F_z strictly positive and F(x,y,zmin)<0,F(x,y,zmax)>0 over entire base rectangle, each (x,y) unique z, continuous graph by IFT. Bound slopes by sup|Fx|/inf|Fz| etc. Output regular patch base, height interval, certified edge slices with exact/interval root witnesses; orient normal by grad F, no triangle mesh topology claim from corners. For other boxes subdivide longest axis with exact partition; unresolved singular cells explicit. If all patches certified, joins only along shared base faces with matching unique roots, otherwise do not claim global watertight surface. Cap cells4096,degree6,depth16.

## Derived acceptance keys and adversarial cases
F=z−x−y on base[0,1]²,z[-1,3] regular, slopes1,1; sphere full box unresolved but exterior boxes excluded; F=xyz near origin singular. Reject sampling signs as proof.

## Public operation
visualization.implicit_surface_patches (R): polynomial:MVPoly,box:Box,tolerance:Q -> regular_patches,empty_cells,unknown_cells,certificates. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/implicit_surface_patches.rs (proposed)
- crates/kernel/tests/implicit_surface_patches_vis_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-043: [implicit curves and inequality regions](../../research/20_GRAPHING_AND_VISUALIZATION.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-079: [certified graphing and geometry visualization](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
