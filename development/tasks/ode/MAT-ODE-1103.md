# MAT-ODE-1103 — Validated analytic continuation of linear holonomic systems

v1 | specification_drafted | ode | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-1102, MAT-ODE-0701, MAT-NUM-0501. Owner assigns execution. Extended scope X-078.

## Mathematical contract and implementation algorithm
For Y'=A(x)Y with rational matrix coefficients and real rational path interval excluding poles, certify ||A||∞≤M on each step by interval arithmetic. Taylor coefficient recurrence from formal expansion A(x0+h)=Σ A_j h^j, Y coefficients y_(n+1)=Σ_{j=0}^n A_j y_(n−j)/(n+1). For validated endpoint use Picard tube or a rigorous analytic remainder: if complex disk radius R about x0 contains no coefficient pole and ||A||≤M on disk (rational complex box bound containing disk), then along radial paths ||Y(z)||∞≤||Y0||∞ exp(MR); Cauchy bound ||y_n||≤K/R^n, tail at |h|<R bounded K(|h|/R)^(N+1)/(1−|h|/R). Review analytic theorem and matrix norm. Compute exact/interval coefficients with input jet box, propagate endpoint enclosures, choose h≤R/2, track actual width and pole-free path. Initial Y0 rational or certified box, dimension≤8, N≤32, steps≤256, derivative/rational degree caps. No continuation across singular points or path-independence for complex loops.

## Derived acceptance keys and adversarial cases
Y'=Y,Y0=1 continuation includes exp1; Y'=Y/(1−x), from0 to1/2 includes2, cannot cross1. Constant zero remains zero. Reject radius with pole inside, tail ignoring initial uncertainty.

## Public operation
ode.holonomic_transport (R): system:[[RationalPoly]],initial:Box,start:Q,end:Q,width:Q -> endpoint:Box,tubes,remainder_certificates,accuracy. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/holonomic_transport.rs (proposed)
- crates/kernel/tests/holonomic_transport_ode_1103.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
