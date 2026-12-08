# MAT-ODE-1104 — Exact index-one linear differential-algebraic reduction

v1 | specification_drafted | ode | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-LIN-0301, MAT-LIN-0803, MAT-ODE-0702. Owner assigns execution. Extended scope X-091.

## Mathematical contract and implementation algorithm
Semi-explicit constant rational system x'=A x+B z+f(t), 0=C x+D z+g(t), D square nonsingular verified, polynomial forcing f,g. Eliminate z=−D^-1(Cx+g), obtain x'=(A−BD^-1C)x+f−BD^-1g. Initial x0 rational; if z0 supplied verify consistency else derive. Solve reduced constant-coefficient system by verified matrix exponential + variation of constants (exact polynomial forcing via augmented state polynomial chain, or validated Taylor). Reconstruct z, verify original algebraic constraint at all times by identity and differential residual. If D singular, no index claim; unsupported, not no solution. n_x+n_z≤8, degree≤4, caps. No arbitrary nonlinear DAE or hidden differentiation.

## Derived acceptance keys and adversarial cases
x'=z,0=x+z ->x=e^-t x0,z=−x; supplied x0=1,z0=0 inconsistent. x'=z,0=z−t ->x=x0+t²/2,z=t. Reject singular D and ignored initial algebraic consistency.

## Public operation
ode.linear_index_one_dae (R): A:Mat,B:Mat,C:Mat,D:Mat,f:[Poly],g:[Poly],initial:Vec,algebraic_initial:Vec optional -> reduced_system,solution_or_enclosure,consistency_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/linear_dae.rs (proposed)
- crates/kernel/tests/linear_dae_ode_1104.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-067: [fraction-free elimination, exact rank and linear-system certificates](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
