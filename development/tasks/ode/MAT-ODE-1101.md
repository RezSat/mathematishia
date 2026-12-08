# MAT-ODE-1101 — Exact Ore differential operator arithmetic over rational functions

v1 | specification_drafted | ode | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0902, MAT-LIN-0301. Owner assigns execution. Extended scope X-076.

## Mathematical contract and implementation algorithm
Represent L=Σ a_i(x) D^i with Q(x) coefficients on left, D=d/dx. Product (aD^i)(bD^j)=Σ_{k=0}^i C(i,k) a b^(k) D^(i−k+j), from Leibniz; noncommutative order preserved. Add, compose, apply to rational function, normalize monic only where leading coefficient nonzero; retain coefficient singularities. Right division L=Q M+R via leading cancellation q=(lcL/lcM)D^(ordL−ordM), subtract qM, degree drops. Verify identity, remainder order and coefficient guards. No commutative polynomial division. Right gcd via Euclid with orientation, verify common right divisor and left Bézout; lclm closure next task. order≤8, coefficient degree≤16, operations≤4096.

## Derived acceptance keys and adversarial cases
D*x=xD+1, xD*D=xD²; D²*x=xD²+2D. (D²−1) right divisible by D−1 with quotient D+1. Reject swapping composition order, dividing zero.

## Public operation
ode.operator_compose (structured): left:DifferentialOperator,right:DifferentialOperator,operation:compose|right_divrem|right_gcd -> operator_or_quotient_remainder,identity_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/ore_operator.rs (proposed)
- crates/kernel/tests/ore_operator_ode_1101.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
