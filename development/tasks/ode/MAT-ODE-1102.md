# MAT-ODE-1102 — Holonomic sums and products through differential state spaces

v1 | specification_drafted | ode | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-1101, MAT-ODE-0307, MAT-LIN-0301. Owner assigns execution. Extended scope X-077.

## Mathematical contract and implementation algorithm
For functions satisfying monic linear ODEs of orders r,s with Q(x) coefficients and initial jets at ordinary rational point, companion systems Y'=A Y, Z'=B Z. Sum state W=(Y,Z) block-diag, output f+g row c. Product W=Y⊗Z, W'=(A⊗I+I⊗B)W, output f g first tensor coordinate. Derivative rows c_0=c,c_(k+1)=c_k'+c_k M. Find first dependence over Q(x) of rows c_0..c_d (d state dimension), giving monic annihilator of output; exact rational function Gaussian elimination and verify row relation. Compute initial jets by row evaluations at ordinary point; if annihilator leading normalization has pole at point, keep state system representation or find admissible ordinary point with certified initial transport, no false uniqueness. Difference/differentiation/integration via row or augmented state (u'=output) analogous. This proves annihilation, not canonical minimal operator of function; dependence dimension upper bound. d≤16, orders≤4, coefficient growth cap.

## Derived acceptance keys and adversarial cases
sin x+cos x annihilated by D²+1 (if redundant state produces higher annihilator acceptable verified); exp x*exp(2x) annihilated D−3; sin²x by D³+4D, initial0,0,2. Reject treating any solution of annihilator as selected function without initial data.

## Public operation
ode.holonomic_closure (structured): left:HolonomicSpec,right:HolonomicSpec optional,operation:sum|product|differentiate|integrate,initial_point:Q -> annihilator,state_system,initial_jet,certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/holonomic_closure.rs (proposed)
- crates/kernel/tests/holonomic_closure_ode_1102.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
