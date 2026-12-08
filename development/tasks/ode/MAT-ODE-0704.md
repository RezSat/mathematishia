# MAT-ODE-0704 — Finite-mode Poisson/Laplace boundary problem on rectangles

v1 | specification_drafted | ode | #185 | high risk | large | priority 77 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0501. Reverse dependency edges derived from task index. Owner manages implementation.

## Mathematical contract, algorithm and implementation boundary
For rectangular (0,L)×(0,H), homogeneous Dirichlet on all sides, forcing f(x,y)=Σ_{m,n finite} a_mn sin(mπx/L) sin(nπy/H), solve −Δu=f with u=Σ a_mn/[π²(m²/L²+n²/H²)] times same modes. L,H>0 rational, m,n positive integer<=16, <=32 modes, a rational. Verify each eigenfunction, positive denominator, boundary vanishing and source reconstruction. Uniqueness in reviewed C² interior/C¹ closure class via Green identity ∫|∇w|²=0 for harmonic difference and zero boundary; state regularity explicitly. Nonhomogeneous boundary initial slice harmonic linear/affine function with supplied boundary trace and verified Δ=0; no general spectral expansion or infinite convergence claim. Output symbolic π and trig exact.

## Derived acceptance keys and adversarial tests
L=H=1, f=sinπx sinπy ->u=f/(2π²); f0 ->u0 homogeneous; forcing m2,n1 denom5π². Reject zero mode under Dirichlet, wrong sign Laplacian, incorrect boundary.

## Source and ownership
PDE finite modes and multivariate derivative tasks.
- crates/kernel/src/poisson_modes.rs (proposed path)
- crates/kernel/tests/poisson_modes_mat_ode_0704.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and exposure
Use private checked constructors and typed certificate/result. Retain exact/approximate, domain and completeness distinctions, invalid/undefined/unsupported/partial/resource outcomes; never convert a refusal to a mathematical answer. Charge one cumulative work budget including verifier; validate dimensions, bits, degree, terms and result sizes before allocation. Caps are proposed starting limits and must not bypass existing ones. No production CAS/LLM, no unapproved dependency. Native Rust implementation then operation-specific CLI JSON and Python parity; no independent Python solver. Add positive, degenerate, negative, adversarial and metamorphic tests, separate independently held-out keys. Public keys above are reasoned, not executed. Actual fmt/check/clippy/test --workspace per ENGINEERING.md, exact-head CI, independent mathematical review, post-merge evidence. No readiness promotion on CI alone.

## References
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-065: [Laplace, Fourier and special-function algorithms with domains](../../research/34_UNDERGRADUATE_AND_APPLIED_ALGORITHMS.md)
- ALG-073: [differential equations — symbolic classifications and verified solutions](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
