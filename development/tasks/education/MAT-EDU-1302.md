# MAT-EDU-1302 — Verified ODE and multivariate calculus derivation templates

v1 | specification_drafted | education | #185 | high risk | priority 75 | large | source 2671d5a6ff70659cfa9ead17e87272e358b18090. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-EDU-1202, MAT-ODE-0301, MAT-ODE-0401, MAT-MVC-0303. Owner assigns execution. Extended scope X-157.

## Mathematical contract and implementation algorithm
Project actual ODE certificate into steps: identify admitted class from equation coefficients, separate equilibria before dividing y factors, integrating factor with derivative, solve characteristic polynomial with multiplicities/conjugate modes, substitute solution and initial conditions, preserve connected interval. Multivariate extrema: gradient/Hessian, critical set via exact solver, Sylvester/inertia classification with degenerate unknown, constrained regular/singular and boundary cases; show exact candidate comparisons. No fabricated classification of arbitrary ODE or Hessian semidefinite as min. Step verifier reconstructs mathematical claim from source and prior evidence. Cap128 trace steps, complete solution separate.

## Derived acceptance keys and adversarial cases
y'=y² includes equilibrium0 and y=1/(C−x); y''+y=0 basis sin/cos with checked residual; f=x²+y² critical0 positive definite min; x²−y² saddle. Reject lost equilibrium or repeated root mode.

## Public operation
education.advanced_methods (R): problem:TypedProblem,kind:ode|multivariate_extrema,max_steps:N -> verified_result,checked_derivation,trace_status. Proposed additive operation, not currently advertised. Native Rust authority; linked parity task supplies one shared adapter.

## Ownership and source reconciliation
Read pinned source and prerequisite implementations; reuse existing checked scalar, polynomial, context and route interfaces. Proposed paths are not evidence of absence.
- crates/kernel/src/advanced_teaching.rs (proposed)
- crates/kernel/tests/advanced_teaching_edu_1302.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Use private checked constructors, input-bound proof/certificate, preserve guards and separate exact/approximate, existence/uniqueness/completeness. Distinguish invalid, undefined, unsupported, partial and resource; cap bits/shape/degree/proof/output before allocation; one cumulative budget including verifier. Proposed caps cannot exceed reviewed active policy. Native Rust only; no external CAS/LLM or unapproved dependency. Test every positive/adversarial fixture, separately controlled unseen keys, metamorphic/degenerate cases, mutated certificates; actual fmt/check/clippy/test --workspace, native and installed CLI/Python parity, exact-head CI and post-merge evidence. Coordinator-derived keys not executed tests. Independent mathematical review and verified dependencies required. No worker infrastructure.

## Research anchors
- ALG-017: [checked derivations](../../research/18_TEACHING_AND_PROOFS.md)
- ALG-018: [multivariate derivatives and stationary-point classification](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-024: [separable and first-order linear ODEs](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching traces, hints and answer checking](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
