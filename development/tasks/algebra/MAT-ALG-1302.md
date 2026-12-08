# MAT-ALG-1302 — Exact algebraic power-series branch from implicit regular equation

v1 | specification_drafted | algebra | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-SER-0302, MAT-ALG-0802, MAT-SOL-1101. Owner assigns execution. Extended scope X-132.

## Mathematical contract and implementation algorithm
For F(x,y)∈Q[x,y], rational x0,y0 with F=0,F_y≠0, seek y(x0+t)=y0+Σ c_k t^k. For k=1..N, substitute known truncated series with c_k=0; e_k=[t^k]F; choose c_k=−e_k/F_y(x0,y0). Reason only linear y variation c_k t^k contributes at degree k; coefficients lower order unchanged. Verify residual coefficients0 through N, uniqueness by induction. For selected real algebraic y0 use exact field K polynomial operations if F_y sign/nonzero verified, same recurrence. Analytic implicit function theorem guarantees local analytic branch, but finite jet does not give explicit convergence radius or error; report formal jet plus local theorem, not numerical accuracy. Singular F_y=0 route Puiseux research, no divide0. N≤64, degree≤8, series/field bit caps.

## Derived acceptance keys and adversarial cases
F=y²−(1+x), x0=0,y0=1 ->1+x/2−x²/8+x³/16; negative branch signs opposite. F=y²−x at0,0 singular unsupported. F=y−x² exact finite jet. Reject wrong branch or unproved F_y.

## Public operation
series.implicit_algebraic_branch (Q|R): equation:MVPoly,point:Vec_or_Root,order:N -> coefficients,formal_residual,regularity_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/implicit_series.rs (proposed)
- crates/kernel/tests/implicit_series_alg_1302.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-049: [arithmetic across algebraic fields with selected embeddings](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-066: [multivariate differentiation, constrained extrema and coordinate transformations](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
