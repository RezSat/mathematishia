# MAT-ODE-0901 — Certified finite-difference heat equation with stability and error bounds

v1 | specification_drafted | ode | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0501, MAT-LIN-0701. Reverse dependency edges derived. Owner manages implementation. Extended scope: X-037.

## Mathematical contract and implementation algorithm
1D heat u_t=κ u_xx on [0,L], κ,L>0 rational, zero Dirichlet, uniform grid h=L/N,N≤64, time step Δt>0 with r=κΔt/h²≤1/2. Explicit update u_i^{k+1}=r u_(i−1)^k+(1−2r)u_i^k+r u_(i+1)^k, boundaries0. Convex coefficients imply max norm stability ≤1, positivity and discrete maximum principle. For exact smooth solution with supplied/proved sup |u_tt|≤M_t, |u_xxxx|≤M_x on space-time slab, local defect ≤ Δt² M_t/2 + κΔt h² M_x/12 by Taylor; global nodal error≤initial error + k*local defect (stability). Use finite sine modes to derive derivative bounds (|sin|≤1,exp decay) and initial enclosures. Without certified derivative bounds return discrete approximation only, no continuum error. Exact rational grid values or outward dyadic; include rounding error each step in recurrence. cap steps4096,cells64, total budget. No arbitrary stiff/PDE claim.

## Derived acceptance keys and adversarial tests
N2,L1,h1/2,κ1,Δt1/8 r1/2, initial center1 boundaries0 ->center0 next (discrete stable but inaccurate, error bound required). r>1/2 reject stability claim. Constant zero exact. Finite sine mode sinπx exp−π²t compare certified envelope. Reject missing truncation/rounding.

## Source and proposed exclusive ownership
Finite-mode heat task and sparse matrix work; no deployment.
- crates/kernel/src/heat_difference.rs (proposed path)
- crates/kernel/tests/heat_difference_mat_ode_0901.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public interface
Private checked constructors, original source/domain guards, exact/approximate and soundness/completeness separately; invalid/undefined/unsupported/partial/resource distinguished. One cumulative work budget including verifier; validate scalar/degree/shape/term/proof/output caps before allocation. Proposed caps cannot override current limits. Native Rust only, no production CAS/LLM or unapproved dependency. Add operation-specific public Rust/CLI/Python parity using the separately versioned proposed operation wire, not an independent Python solver. Test derived keys, independent unseen fixtures, degenerate and forged evidence, metamorphic cases, actual cargo fmt/check/clippy/test --workspace, exact-head CI and post-merge evidence. Independent mathematical review required; no readiness claim. References are research anchors; new derivations explicitly proposed.

## Research
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
