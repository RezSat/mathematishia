# MAT-ODE-0902 — Exact discrete Poisson solve and continuum error certificate

v1 | specification_drafted | ode | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0704, MAT-LIN-0702. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-037.

## Mathematical contract and implementation algorithm
Rectangular grid [0,L]×[0,H], homogeneous Dirichlet, rational uniform hx,hy, interior dimensions≤8 each. Five-point −Δ_h u=f: diagonal2/hx²+2/hy², neighbors−1/h², boundary terms zero. Sparse SPD via discrete energy sum of squared edge differences, solve exact CG or dense under cap, verify residual. For continuum C4 solution with bounds M_xxxx,M_yyyy, truncation max τ≤hx² M_xxxx/12+hy² M_yyyy/12. Discrete barrier w(x,y)=x(L−x)/2 satisfies −Δ_h w=1, w≥0 boundary; by discrete maximum principle |error|≤τ max w=τ L²/8 (also choose y barrier min). Add algebraic residual max times same bound for approximate solve. Derive proof compare e±τ w, no arbitrary smoothness assumption. If bounds unavailable return discrete solution only. Max interior64, rational bits/work, no full finite element/PDE.

## Derived acceptance keys and adversarial tests
L=H=1,Nx=Ny=2, one interior, f=1, diag16, u=1/16; zero f zero. Exact continuum u=x(1−x)y(1−y), polynomial forcing, fourth pure derivatives0, grid exact (center1/16). Reject wrong sign neighbor and continuum exact claim without truncation proof.

## Source and proposed exclusive ownership
Sparse/CG and finite-mode PDE tasks.
- crates/kernel/src/poisson_difference.rs (proposed path)
- crates/kernel/tests/poisson_difference_mat_ode_0902.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
