# MAT-ODE-1001 — Exact 1D piecewise-linear finite-element Poisson reference

v1 | specification_drafted | ode | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ODE-0902, MAT-LIN-0701. Owner manages implementation. Extended scope X-061.

## Mathematical contract and implementation algorithm
Strictly increasing rational mesh, −(k u')'=f homogeneous Dirichlet, positive rational piecewise constant k and piecewise polynomial f. P1 element stiffness k/h[[1,−1],[−1,1]], load integrate f(x_e+h t)*(1−t),f*t times h on t∈[0,1] exactly. Assemble, remove boundary dofs, SPD by Σk(u_{e+1}−u_e)^2/h>0 for nonzero zero-boundary vector. Exact solve and residual certificate. Return continuous discrete solution and energy, not continuum exact. If supplied exact polynomial continuum solution independently verify equation/boundary then compute exact H1 energy error by integrals; otherwise no continuum error claim. Cap64 elements,f degree8.

## Derived acceptance keys and adversarial tests
−u''=2 on[0,1], nodes0,1/2,1 ->middle1/4, stiffness4,load1; continuum x(1−x), energy error²1/12. Reject nonpositive k and zero residual called exact continuum.

## Proposed public route
pde.poisson_fem_1d (Q): nodes:Vec,diffusivities:Vec,forcing:[Poly] -> nodal_solution,discrete_residual,energy,continuum_error optional. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/fem_poisson_1d.rs (proposed)
- crates/kernel/tests/fem_poisson_1d_ode_1001.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-025: [constant-coefficient linear ODE and numerical IVP](../../research/11_DIFFERENTIAL_EQUATIONS.md)
- ALG-062: [certified quadrature and numerical ODE building blocks](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- ALG-069: [stable numerical linear algebra and least squares](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
