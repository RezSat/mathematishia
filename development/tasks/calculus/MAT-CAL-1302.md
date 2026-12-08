# MAT-CAL-1302 — Certified improper integrals with algebraic endpoint singularities

v1 | specification_drafted | calculus | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0703, MAT-SEM-1201, MAT-CAL-0311. Owner assigns execution. Extended scope X-135.

## Mathematical contract and implementation algorithm
Admit ∫_a^b (x−a)^p (b−x)^q R(x) dx, a<b rational,p,q rational, R rational with no poles on [a,b] (complete denominator sign proof). For p,q>−1, split at a+ε,b−ε, R bound M, left tail bound M*C ε^(p+1)/(p+1), C=max((b−a)^q,(b−a−ε)^q); right analogous. Evaluate powers by certified positive real exp/log or algebraic root; integrate interior certified Taylor/range, add signed tail interval ±. If R has exact zeros at endpoints, factor multiplicities and shift effective p,q before classifying; if effective exponent≤−1 and nonzero continuous endpoint coefficient, divergence of corresponding one-sided improper integral by comparison with signed power (proof local lower |R|). Handle R identically0 with source domain, no principal value. Optional beta substitution for R polynomial via exact beta moments. Cap degree≤8, exponent denom≤8, ε halvings128, panels4096, target width explicit.

## Derived acceptance keys and adversarial cases
∫0^1 x^-1/2=2, ∫0^1 x^-1 diverges; x^-2*x³ ->x effective exponent1, integral1/2, original endpoint excluded. ∫0^1 [x(1−x)]^-1/2=π (beta). Reject missing tail, cancellation of opposite divergent sides.

## Public operation
calculus.improper_algebraic (R): interval:Interval,left_exponent:Q,right_exponent:Q,rational:RationalPoly,width:Q -> convergence_status,value_enclosure_or_divergence_certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/algebraic_improper.rs (proposed)
- crates/kernel/tests/algebraic_improper_cal_1302.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-021: [finite power series and convergence](../../research/10_SERIES_AND_TRANSFORMS.md)
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
