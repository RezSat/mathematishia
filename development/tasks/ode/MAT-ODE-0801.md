# MAT-ODE-0801 — Euler–Cauchy differential equations with exact branch intervals

v1 | specification_drafted | ode | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0401, MAT-TRI-0601. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-016.

## Mathematical contract and implementation algorithm
Admit second-order x² y''+a x y'+b y=0, a,b rational, x>0 or x<0 declared connected component excluding0. Substitute t=ln|x|, y(x)=u(t), x y'=u', x²y''=u''−u', reduces u''+(a−1)u'+b u=0. Solve characteristic polynomial r²+(a−1)r+b, exact real/complex roots, map modes: distinct real |x|^r, repeated |x|^r(C1+C2 ln|x|), conjugate α±iβ gives |x|^α(C1 cos(β ln|x|)+C2 sin(...)). Verify chain substitution and basis completeness on component, independent constants on each side. IVP at x0!=0 using exact/symbolic derivative matrix if evaluable, no solution continuation across singular0. Domain positive powers of |x|; integer exponents could simplify only preserving guard. Degree2, nodes≤512.

## Derived acceptance keys, adversarial and boundary cases
x²y''−xy'+y=0 ->(C1+C2 ln|x|)|x| (repeated r1). x²y''+xy'+y=0 ->C1 cos ln|x|+C2 sin ln|x|. x²y''=0 ->C1+C2|x| on each side (equivalent affine). Reject ln x on negative side or x=0 included.

## Source and exclusive proposed ownership
Constant coefficient ODE and log differentiation tasks.
- crates/kernel/src/euler_cauchy.rs (proposed path)
- crates/kernel/tests/euler_cauchy_mat_ode_0801.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-024: [separable and first-order linear ODEs](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
