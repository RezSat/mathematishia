# MAT-CAL-1103 — Elementary integration of exponential Laurent-polynomial towers

v1 | specification_drafted | calculus | #185 | high risk | priority 77 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0901, MAT-CAL-0902, MAT-CAL-0402. Owner assigns execution. Extended scope X-072.

## Mathematical contract and implementation algorithm
For t=exp p(x), nonconstant p∈Q[x], integrand Σ_{k=−m}^n r_k(x)t^k with rational coefficients. k0 rational integral; each k≠0 solve g_k'+k p' g_k=r_k using complete MAT-CAL-0601 finite ansatz. If all solve, primitive rational part plus Σg_k t^k. For nonelementary verdict extend Liouville coefficient argument: at t=∞ compare positive powers, at t=0 negative powers; log derivatives have no positive powers at ∞ or negative at0 because D t=a t preserves valuations. Rational primitive terms' Laurent expansions at both ends give required coefficient rational solutions. Independent theorem review of differential field constants/transcendence and Liouville extension before enabling proved_non_elementary. If any k impossible, preserve verified elementary terms and residual; theorem-gated nonelementary status or unknown. No mixed denominator in t, no general Risch. m,n≤6, degree≤8, cumulative work.

## Derived acceptance keys and adversarial cases
e^x+e^-x ->e^x−e^-x; x e^x+1/x ->(x−1)e^x+ln|x|; e^(-x²)+e^(x²) requires both coefficient decisions, cannot cancel different powers. Reject missing negative powers or unsupported residual marked zero.

## Public operation
calculus.integrate_exponential_laurent (R): exponent:Poly,terms:[{power:Z,coefficient:RationalPoly}] -> primitive,residual,elementarity_status,certificate. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task must provide one shared typed adapter for CLI and Python.

## Ownership and source reconciliation
Read pinned kernel exact scalar, polynomial, context and relevant preceding task implementations; do not duplicate existing behavior. Proposed paths are not evidence of absence.
- crates/kernel/src/exp_laurent_integral.rs (proposed)
- crates/kernel/tests/exp_laurent_integral_cal_1103.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required before implementation admission. No worker infrastructure.

## Research anchors
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
