# MAT-ODE-0802 — Frobenius series at a regular singular point, nonresonant slice

v1 | specification_drafted | ode | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0307, MAT-SER-0302. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-016.

## Mathematical contract and implementation algorithm
Normalize x² y''+x p(x)y'+q(x)y=0 with p,q∈Q[x], analytic at0, x>0. Indicial I(r)=r(r−1)+p0 r+q0. For supplied selected real algebraic root r, ansatz y=x^r Σ_{n>=0} c_n x^n,c0=1. For n>=1, I(r+n)c_n=−Σ_{j=1}^n [(r+n−j)p_j+q_j] c_(n−j), missing coeff0. Compute over K=Q(r), check I(r+n)≠0 exactly; if resonance, return coefficients until first obstruction and explicit unsupported logarithmic/resonant branch, not arbitrary division. If two distinct roots difference not integer, two formal Frobenius series; convergence and actual fundamental solution require reviewed regular-singular theorem and analytic radius bound (not inferred from finite jet). Return formal coefficients and residual through order N, domain x>0. N≤64, degree p,q≤8, field cap. For exact terminating series verify all remaining recurrence zero by finite polynomial substitution.

## Derived acceptance keys, adversarial and boundary cases
Euler x²y''−xy'+y=0 indicial(r−1)², r1 coefficients0 beyond c0, second log mode via prior task. Bessel x²y''+xy'+(x²−1)y=0 indicial r²−1, r1 c2=−1/8,c4=1/192, odd zero. r=−1 resonance n2. Reject divide by I=0 or claim convergence from residual only.

## Source and exclusive proposed ownership
Ordinary-point series and selected algebraic field; Frobenius theorem review required.
- crates/kernel/src/frobenius.rs (proposed path)
- crates/kernel/tests/frobenius_mat_ode_0802.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-064: [formal power series vs analytic convergence](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
