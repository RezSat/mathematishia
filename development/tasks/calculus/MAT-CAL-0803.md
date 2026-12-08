# MAT-CAL-0803 — Exact substitution for rational functions of exponential generators

v1 | specification_drafted | calculus | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0401, MAT-CAL-0602. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-006.

## Mathematical contract and implementation algorithm
Admit rational R(exp(a x+b)) with a,b rational,a!=0 and R∈Q(t). t=e^(ax+b)>0, dt/dx=a t. Reduce integral to rational ∫R(t)/(a t) dt using verified rational integration, then substitute t expression into primitive or formal LogTrace. Original domain R denominator at t positive retained; artificial t=0 exclusion always true by exp positivity; no global extension across real positive roots of denominator. For real primitive branch use log|G| or atan accepted and guard proof; if formal complex LogTrace cannot be converted, return explicitly local formal primitive or partial according to contract. Verify chain derivative (dF/dt)*(a t)=R(t), rational cross product and source restrictions; a=0 constant expression if defined. Degree≤8, exact factor cap, substitution expression cap. Does not solve rational function of x and exp x in general.

## Derived acceptance keys, adversarial and boundary cases
∫e^x/(1+e^x) dx=ln(1+e^x); ∫1/(1+e^x) dx=x−ln(1+e^x) equivalent log t−ln(1+t); ∫1/(e^x−1) dx=ln|e^x−1|−x on x≠0. Reject missed 1/(a t) or t>0 guard.

## Source and exclusive proposed ownership
Rational integration and substitution tasks, existing exponential derivative.
- crates/kernel/src/exp_substitution.rs (proposed path)
- crates/kernel/tests/exp_substitution_mat_cal_0803.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-055: [general real rational integration via exact partial fractions](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
