# MAT-ODE-0703 — Certified implicit Euler for scalar dissipative linear IVPs

v1 | specification_drafted | ode | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0308, MAT-NUM-0301. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
Stiff reference slice y'=-λy, λ≥0 rational, exact y0, h>0. Implicit Euler y_{k+1}=y_k/(1+hλ) exact rational, amplification R∈(0,1], stable for all hλ≥0, unlike explicit Euler |1−hλ|>1 when hλ>2. Exact continuum y(t)=y0 e^-λt certified via exp. For validated error without solving whole IVP: local defect in exact solution update τ_k = y(t_{k+1})−R y(t_k), bound |τ_k|≤|y0|*|e^-hλ−R| enclosure; global recurrence |e_{k+1}|≤R|e_k|+bound, initial0, verify geometric accumulated bound. Include optional direct exact solution envelope independent. General y'=-λy+constant shift equilibrium if λ>0; λ0 constant/linear exact. No general stiff nonlinear method claimed; use as benchmark contract. steps<=4096, λh within numerical exponent caps, exact bits.

## Derived acceptance keys and adversarial tests
λ=100,h=.1,y0=1, implicit R=1/11, explicit factor−9 unstable; after two steps 1/121. λ=0 constant1, zero defect. λ=1,h1 exact implicit1/2 vs exp(-1)≈.3679; certified bound contains difference. Reject implicit stability asserted as accuracy or nonlinear uniqueness.

## Source and ownership
MAT-NUM-0301 certified exp, exact recurrence.
- crates/kernel/src/stiff_linear.rs (proposed path)
- crates/kernel/tests/stiff_linear_mat_ode_0703.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
